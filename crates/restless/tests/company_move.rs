//! Export one company from an install and import it into installs that already run others, on
//! isolated `_test` profiles: a PostgreSQL container of the test's own, one plane database per
//! install, `_test` namespaces for every volume and container, and temporary homes. The cells and
//! Authority schemas are made by the engine itself, as a running plane makes them.
//!
//! Run explicitly:
//! RESTLESS_TEST_RUNTIME_IMAGE=<image with sh, find and tar; postgres:17-alpine works> \
//! scripts/restless-cargo test -p restless --test company_move -- --ignored --nocapture

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PASSWORD: &str = "movepassword123";
const PLANTED: &str = "planted-secret-value-6d1f2a";
const CONNECTION_ID: &str = "0123456789abcdef0123456789abcdef";

fn docker(args: &[&str]) -> Result<String, String> {
    let output = Command::new("docker")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn write_private(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
}

struct Install {
    namespace: String,
    home: PathBuf,
    plane_db: String,
}

struct Fixture {
    id: String,
    image: String,
    postgres: String,
    port: u16,
    scratch: PathBuf,
    installs: Vec<Install>,
    volumes: Vec<String>,
    containers: Vec<String>,
}

impl Fixture {
    fn admin(&self, database: &str) -> String {
        format!(
            "postgres://postgres:{PASSWORD}@127.0.0.1:{}/{database}",
            self.port
        )
    }
    /// SQL as the server's superuser, or as the role a URL names, run inside the container.
    fn sql(&self, url: &str, sql: &str) -> Result<String, String> {
        let mut parsed = url::Url::parse(url).unwrap();
        parsed.set_host(Some("127.0.0.1")).unwrap();
        parsed.set_port(Some(5432)).unwrap();
        let output = Command::new("docker")
            .args([
                "exec",
                "-i",
                &self.postgres,
                "psql",
                "-X",
                "-q",
                "-A",
                "-t",
                "-v",
                "ON_ERROR_STOP=1",
                "-d",
                parsed.as_str(),
                "-c",
                sql,
            ])
            .output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
    fn install(&mut self, prefix: &str) -> usize {
        let namespace = format!("{prefix}{}_test", self.id);
        let home = self.scratch.join(prefix).join("state");
        let plane_db = format!("restless_plane_{namespace}");
        self.sql(
            &self.admin("postgres"),
            &format!("CREATE DATABASE {plane_db}"),
        )
        .unwrap();
        write_private(
            &home.join("orgintel.toml"),
            &format!("database_url = \"{}\"\n", self.admin(&plane_db)),
        );
        self.installs.push(Install {
            namespace,
            home,
            plane_db,
        });
        self.installs.len() - 1
    }
    fn plane(&self, install: usize) -> String {
        self.admin(&self.installs[install].plane_db)
    }
    fn home(&self, install: usize) -> &Path {
        &self.installs[install].home
    }
    fn volume(&self, install: usize, kind: &str, company: &str) -> String {
        format!(
            "restless-{}-{kind}-{company}",
            self.installs[install].namespace
        )
    }
    fn restless(&self, install: usize, args: &[&str]) -> std::process::Output {
        let install = &self.installs[install];
        Command::new(env!("CARGO_BIN_EXE_restless"))
            .args(args)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap())
            .env("HOME", install.home.parent().unwrap())
            .env("RESTLESS_PROFILE", "test")
            .env("RESTLESS_HOME", &install.home)
            .env("RESTLESS_PORT_OFFSET", "29000")
            .env("RESTLESS_RESOURCE_NAMESPACE", &install.namespace)
            .env("RESTLESS_COMPANY_IMAGE", &self.image)
            .env("RESTLESS_POSTGRES_CONTAINER", &self.postgres)
            .env("PLANTED_TOKEN", PLANTED)
            .output()
            .unwrap()
    }
    fn cell_url(&self, install: usize, company: &str) -> String {
        std::fs::read_to_string(
            self.home(install)
                .join("cells")
                .join(company)
                .join("database.url"),
        )
        .unwrap()
        .trim()
        .to_string()
    }
    /// A cell exactly as the plane opens one: database, login, migrations, Documents login.
    fn open_cell(
        &self,
        runtime: &tokio::runtime::Runtime,
        install: usize,
        company: &str,
    ) -> restless_orgintel::OrgIntel {
        std::env::set_var(
            "RESTLESS_RESOURCE_NAMESPACE",
            &self.installs[install].namespace,
        );
        runtime
            .block_on(restless_engine::daemon::ensure_cell_orgintel(
                self.home(install),
                &self.plane(install),
                company,
            ))
            .unwrap_or_else(|error| panic!("open {company}: {error:#}"))
    }
    fn file_in(&self, volume: &str, path: &str) -> String {
        docker(&[
            "run",
            "--rm",
            "--entrypoint",
            "sh",
            "-v",
            &format!("{volume}:/v:ro"),
            &self.image,
            "-c",
            &format!("cat /v/{path}; stat -c ' %u:%g' /v/{path}"),
        ])
        .unwrap()
    }
    fn seed_volume(&mut self, volume: &str, labels: &[String], script: &str) {
        let mut create = vec!["volume".to_string(), "create".to_string()];
        for label in labels {
            create.extend(["--label".to_string(), label.clone()]);
        }
        create.push(volume.to_string());
        docker(&create.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
        self.volumes.push(volume.to_string());
        docker(&[
            "run",
            "--rm",
            "--user",
            "0:0",
            "--entrypoint",
            "sh",
            "-v",
            &format!("{volume}:/v"),
            &self.image,
            "-c",
            script,
        ])
        .unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for container in &self.containers {
            let _ = docker(&["rm", "-f", container]);
        }
        let _ = docker(&["rm", "-f", "-v", &self.postgres]);
        for volume in &self.volumes {
            let _ = docker(&["volume", "rm", "-f", volume]);
        }
        let _ = std::fs::remove_dir_all(&self.scratch);
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn json(output: &std::process::Output, what: &str) -> serde_json::Value {
    assert!(
        output.status.success(),
        "{what} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

/// A source company as a Cloud plane holds it: chats, Work, Library, a lesson, a schedule,
/// Authority records that refer to each other and from the company database, a tool connection,
/// a Telegram link, granted accounts, the Cloud's model relay and secrets by name.
fn seed_source(fixture: &mut Fixture, runtime: &tokio::runtime::Runtime, install: usize) {
    let company = "acme_test";
    let org = fixture.open_cell(runtime, install, company);
    runtime.block_on(async {
        org.ensure_actor("owner", "owner", "owner", "Owner")
            .await
            .unwrap();
        org.ensure_actor("exec", "exec", "exec", "Exec")
            .await
            .unwrap();
        org.send_message("owner", Some("exec"), "Move us to the laptop, please")
            .await
            .unwrap();
        org.record_lesson(restless_orgintel::NewLesson {
            rule: "Quote shipping before promising a delivery date.",
            scope: restless_orgintel::LessonScope::Company,
            source_message_id: None,
            recorded_by: "owner",
        })
        .await
        .unwrap();
        org.close().await;
    });
    let cell = fixture.cell_url(install, company);
    fixture
        .sql(
            &cell,
            "SET search_path TO acme_test; \
             INSERT INTO work (id, owner_id, commissioned_by, title) VALUES ('11111111-1111-1111-1111-111111111111', 'exec', 'owner', 'Ship the spring catalogue'); \
             INSERT INTO schedules (id, actor_id, reason, fire_at, missed_policy) VALUES ('22222222-2222-2222-2222-222222222222', 'exec', 'Monday stock check', now() + interval '1 day', 'skip'); \
             INSERT INTO library_items (item_key, collection, label, updated_by) VALUES ('file:catalogue.pdf', 'Catalogues', 'Spring catalogue', 'owner');",
        )
        .unwrap();

    let plane = fixture.plane(install);
    runtime
        .block_on(restless_engine::authority::AuthorityStore::connect(&plane))
        .unwrap();
    let approval = fixture
        .sql(
            &plane,
            "WITH a AS (INSERT INTO restless_authority.records (company, kind, actor_id, body) VALUES ('acme_test', 'approval', 'owner', '{\"note\":\"approved the move\"}') RETURNING id) \
             INSERT INTO restless_authority.records (company, kind, actor_id, body) SELECT 'acme_test', 'handover', 'owner', jsonb_build_object('handover_record_id', a.id) FROM a RETURNING body->>'handover_record_id'",
        )
        .unwrap();
    fixture
        .sql(
            &cell,
            &format!("INSERT INTO acme_test.events (kind, body) VALUES ('approval', jsonb_build_object('authority_record_id', '{approval}'))"),
        )
        .unwrap();
    fixture
        .sql(
            &plane,
            "INSERT INTO restless_authority.connections (company, name, kind, endpoint, auth, status, created_by) VALUES ('acme_test', 'crm', 'remote', 'https://crm.example/mcp', '{\"type\":\"bearer\",\"token\":\"infisical:/companies/acme_test/CRM_TOKEN\"}', 'ready', 'owner'); \
             INSERT INTO restless_authority.connection_grants (company, connection, revision, grantee, tools, granted_by) VALUES ('acme_test', 'crm', gen_random_uuid(), 'exec', '[\"search\"]', 'owner'); \
             INSERT INTO restless_authority.telegram_links (company, token_reference, bot_username, cockpit_origin, started_by) VALUES ('acme_test', 'infisical:/companies/acme_test/TELEGRAM_BOT_TOKEN', 'acme_bot', 'https://old.example', 'owner'); \
             INSERT INTO restless_authority.model_cooldowns (company, model, kind, reason, retry_at) VALUES ('acme_test', 'anthropic/claude', 'quota', 'busy', now() + interval '1 hour'); \
             INSERT INTO restless_authority.owner_accounts (id, kind, label, provider, identity_key) VALUES ('acc-src-1', 'github', 'GitHub', 'github', 'github:123'), ('acc-src-2', 'website_login', 'eBay', 'ebay', 'ebay:shop'); \
             INSERT INTO restless_authority.owner_account_grants (id, account_id, company, abilities, limits, who, created_by) VALUES \
               ('grant-1', 'acc-src-1', 'acme_test', '{}', '{}', '{}', 'owner'), ('grant-2', 'acc-src-2', 'acme_test', '{}', '{}', '{}', 'owner');",
        )
        .unwrap();

    let home = fixture.home(install).to_path_buf();
    write_private(
        &home.join("companies/acme_test.toml"),
        "name = \"acme_test\"\nmission = \"Sell moved goods\"\nmodel = \"anthropic/claude-sonnet-5\"\ndecision_model = \"included\"\n\n[credentials]\n\"model.inference.anthropic\" = \"hosted-model-relay:v1\"\n\"resend.production\" = \"infisical:/companies/acme_test/RESEND_API_KEY\"\n\"custom.token\" = \"env:PLANTED_TOKEN\"\n",
    );
    write_private(
        &home.join("cells/acme_test/spend/spend.jsonl"),
        "{\"request_id\":\"33333333-3333-3333-3333-333333333333\",\"company_id\":\"acme_test\",\"model\":\"anthropic/claude\",\"input_tokens\":10,\"output_tokens\":5,\"cost_micro_usd\":4200}\n",
    );

    let volume = fixture.volume(install, "vol", company);
    fixture.seed_volume(&volume, &[], "mkdir -p /v/repo && printf 'catalogue draft' > /v/repo/notes.md && chown 2000:2000 /v/repo/notes.md");
    let attachments = fixture.volume(install, "att", company);
    fixture.seed_volume(&attachments, &[], "printf 'kept file' > /v/kept.txt");
    let namespace = fixture.installs[install].namespace.clone();
    let tool = fixture.volume(install, "mcp-data", "acme_test-notes");
    fixture.seed_volume(
        &tool,
        &[
            "io.restless.company=acme_test".into(),
            format!("io.restless.namespace={namespace}"),
            "io.restless.mcp-data=notes".into(),
        ],
        "printf 'tool state' > /v/state.db",
    );
    // A running computer, which the export stops for the copy and starts again.
    let container = format!("restless-{namespace}-co-acme_test");
    docker(&[
        "run",
        "-d",
        "--name",
        &container,
        "--entrypoint",
        "sleep",
        "-v",
        &format!("{volume}:/company"),
        &fixture.image,
        "600",
    ])
    .unwrap();
    fixture.containers.push(container);
}

/// A different company that happens to share the name, already running at the destination.
fn seed_resident(fixture: &mut Fixture, runtime: &tokio::runtime::Runtime, install: usize) {
    let org = fixture.open_cell(runtime, install, "acme_test");
    runtime.block_on(async {
        org.ensure_actor("owner", "owner", "owner", "Owner")
            .await
            .unwrap();
        org.ensure_actor("exec", "exec", "exec", "Exec")
            .await
            .unwrap();
        org.send_message("owner", Some("exec"), "I am the resident acme")
            .await
            .unwrap();
        org.close().await;
    });
    let plane = fixture.plane(install);
    runtime
        .block_on(restless_engine::authority::AuthorityStore::connect(&plane))
        .unwrap();
    fixture
        .sql(
            &plane,
            "INSERT INTO restless_authority.records (company, kind, actor_id, body) VALUES \
               ('acme_test', 'approval', 'owner', '{\"n\":1}'), ('acme_test', 'approval', 'owner', '{\"n\":2}'), ('acme_test', 'approval', 'owner', '{\"n\":3}'); \
             INSERT INTO restless_authority.owner_accounts (id, kind, label, provider, identity_key) VALUES ('acc-dst-9', 'github', 'My GitHub', 'github', 'github:123');",
        )
        .unwrap();
    let home = fixture.home(install).to_path_buf();
    write_private(
        &home.join("companies/acme_test.toml"),
        "name = \"acme_test\"\nmission = \"The resident\"\n",
    );
    write_private(
        &home.join("owner-model-connections.json"),
        &format!("{{\"connections\":[{{\"id\":\"{CONNECTION_ID}\",\"label\":\"My Anthropic\",\"provider\":\"anthropic\",\"kind\":\"api_key\"}}]}}"),
    );
    let volume = fixture.volume(install, "vol", "acme_test");
    fixture.seed_volume(&volume, &[], "printf 'resident file' > /v/own.txt");
}

fn resident_untouched(fixture: &Fixture, install: usize) {
    let plane = fixture.plane(install);
    assert_eq!(
        fixture
            .sql(&plane, "SELECT string_agg(body->>'n', ',' ORDER BY id) FROM restless_authority.records WHERE company = 'acme_test'")
            .unwrap(),
        "1,2,3"
    );
    assert_eq!(
        fixture
            .sql(
                &fixture.cell_url(install, "acme_test"),
                "SELECT string_agg(body, '|') FROM acme_test.messages"
            )
            .unwrap(),
        "I am the resident acme"
    );
    assert_eq!(
        std::fs::read_to_string(fixture.home(install).join("companies/acme_test.toml")).unwrap(),
        "name = \"acme_test\"\nmission = \"The resident\"\n"
    );
    assert_eq!(
        fixture.file_in(&fixture.volume(install, "vol", "acme_test"), "own.txt"),
        "resident file 0:0"
    );
}

/// What a moved company must still hold, under whatever name it now has.
fn company_holds_its_history(fixture: &Fixture, install: usize, company: &str) {
    let cell = fixture.cell_url(install, company);
    let one = |sql: &str| {
        fixture
            .sql(&cell, &format!("SET search_path TO {company}; {sql}"))
            .unwrap()
    };
    assert_eq!(
        one("SELECT body FROM messages"),
        "Move us to the laptop, please"
    );
    assert_eq!(one("SELECT title FROM work"), "Ship the spring catalogue");
    assert_eq!(one("SELECT reason FROM schedules"), "Monday stock check");
    assert_eq!(one("SELECT label FROM library_items"), "Spring catalogue");
    assert_eq!(
        one("SELECT rule FROM company_lessons"),
        "Quote shipping before promising a delivery date."
    );
    let plane = fixture.plane(install);
    let approval = fixture
        .sql(&plane, &format!("SELECT id FROM restless_authority.records WHERE company = '{company}' AND kind = 'approval'"))
        .unwrap();
    assert_eq!(
        fixture
            .sql(&plane, &format!("SELECT body->>'handover_record_id' FROM restless_authority.records WHERE company = '{company}' AND kind = 'handover'"))
            .unwrap(),
        approval,
        "a record's reference to another follows its new number"
    );
    assert_eq!(
        one("SELECT body->>'authority_record_id' FROM events WHERE kind = 'approval'"),
        approval,
        "the company database's reference follows the record's new number"
    );
    assert_eq!(
        fixture.file_in(&fixture.volume(install, "vol", company), "repo/notes.md"),
        "catalogue draft 2000:2000"
    );
    assert_eq!(
        fixture.file_in(&fixture.volume(install, "att", company), "kept.txt"),
        "kept file 0:0"
    );
    let tool = fixture.volume(install, "mcp-data", &format!("{company}-notes"));
    assert_eq!(fixture.file_in(&tool, "state.db"), "tool state 0:0");
    assert_eq!(
        docker(&[
            "volume",
            "inspect",
            "-f",
            "{{index .Labels \"io.restless.company\"}}",
            &tool
        ])
        .unwrap(),
        company
    );
    let spend = std::fs::read_to_string(
        fixture
            .home(install)
            .join("cells")
            .join(company)
            .join("spend/spend.jsonl"),
    )
    .unwrap();
    assert!(
        spend.contains(&format!("\"company_id\":\"{company}\"")),
        "{spend}"
    );
}

#[test]
#[ignore = "requires Docker and RESTLESS_TEST_RUNTIME_IMAGE (an image with sh, find, tar)"]
fn export_then_import_beside_other_companies() {
    let image = std::env::var("RESTLESS_TEST_RUNTIME_IMAGE").expect("RESTLESS_TEST_RUNTIME_IMAGE");
    let postgres_image = std::env::var("RESTLESS_TEST_POSTGRES_IMAGE")
        .unwrap_or_else(|_| "postgres:17-alpine".into());
    let id = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
    let scratch = std::env::temp_dir().join(format!("restless-company-move-{id}_test"));
    std::fs::create_dir_all(&scratch).unwrap();
    let mut fixture = Fixture {
        postgres: format!("restless-cmove-pg-{id}_test"),
        port: free_port(),
        image,
        scratch,
        installs: Vec::new(),
        volumes: Vec::new(),
        containers: Vec::new(),
        id,
    };
    docker(&[
        "run",
        "-d",
        "--name",
        &fixture.postgres,
        "-e",
        &format!("POSTGRES_PASSWORD={PASSWORD}"),
        "-p",
        &format!("127.0.0.1:{}:5432", fixture.port),
        &postgres_image,
    ])
    .unwrap();
    let mut ready = false;
    for _ in 0..120 {
        if fixture.sql(&fixture.admin("postgres"), "SELECT 1").is_ok()
            && std::net::TcpStream::connect(("127.0.0.1", fixture.port)).is_ok()
        {
            ready = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    assert!(ready, "the test database did not start");
    let runtime = tokio::runtime::Runtime::new().unwrap();

    let source = fixture.install("cms");
    let destination = fixture.install("cmd");
    let fresh = fixture.install("cmf");
    seed_source(&mut fixture, &runtime, source);
    seed_resident(&mut fixture, &runtime, destination);
    // An install that has run once has its Authority schema, and no companies yet.
    runtime
        .block_on(restless_engine::authority::AuthorityStore::connect(
            &fixture.plane(fresh),
        ))
        .unwrap();
    let source_cell_password = url::Url::parse(&fixture.cell_url(source, "acme_test"))
        .unwrap()
        .password()
        .unwrap()
        .to_string();

    // Export.
    let archive = fixture.scratch.join("acme.tar");
    let report = json(
        &fixture.restless(
            source,
            &["company", "export", "acme_test", archive.to_str().unwrap()],
        ),
        "export",
    );
    eprintln!("export report: {report:#}");
    assert_eq!(
        std::fs::metadata(&archive).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(report["computer_stopped_for_copy"], true);
    let container = format!(
        "restless-{}-co-acme_test",
        fixture.installs[source].namespace
    );
    assert_eq!(
        docker(&["inspect", "-f", "{{.State.Running}}", &container]).unwrap(),
        "true",
        "the computer stopped for the copy runs again"
    );
    assert!(!fixture
        .home(source)
        .join("runtime-stopped/acme_test")
        .exists());
    let bytes = std::fs::read(&archive).unwrap();
    let contains = |needle: &str| {
        bytes
            .windows(needle.len())
            .any(|window| window == needle.as_bytes())
    };
    assert!(!contains(PLANTED), "a secret value travelled");
    assert!(
        !contains(&source_cell_password),
        "the database password travelled"
    );
    assert!(
        contains("infisical:/companies/acme_test/RESEND_API_KEY"),
        "secret names are listed"
    );
    let secrets = report["secrets"].to_string();
    for name in [
        "infisical:/companies/acme_test/RESEND_API_KEY",
        "env:PLANTED_TOKEN",
        "infisical:/companies/acme_test/CRM_TOKEN",
        "infisical:/companies/acme_test/TELEGRAM_BOT_TOKEN",
    ] {
        assert!(secrets.contains(name), "{name} missing from {secrets}");
    }
    let again = fixture.restless(
        source,
        &["company", "export", "acme_test", archive.to_str().unwrap()],
    );
    assert!(
        !again.status.success(),
        "an existing archive is never replaced"
    );

    // The destination already has a company of that name: refused, and nothing changes.
    let refused = fixture.restless(
        destination,
        &["company", "import", archive.to_str().unwrap()],
    );
    assert!(!refused.status.success());
    let message = String::from_utf8_lossy(&refused.stderr);
    assert!(
        message.contains("refusing to import acme_test"),
        "{message}"
    );
    assert!(message.contains("--as"), "{message}");
    resident_untouched(&fixture, destination);

    // Under another name, beside it.
    for kind in ["vol", "att"] {
        fixture
            .volumes
            .push(fixture.volume(destination, kind, "moved_test"));
        fixture
            .volumes
            .push(fixture.volume(fresh, kind, "acme_test"));
    }
    fixture
        .volumes
        .push(fixture.volume(destination, "mcp-data", "moved_test-notes"));
    fixture
        .volumes
        .push(fixture.volume(fresh, "mcp-data", "acme_test-notes"));
    let output = fixture.restless(
        destination,
        &[
            "company",
            "import",
            archive.to_str().unwrap(),
            "--as",
            "moved_test",
        ],
    );
    let report = json(&output, "import --as");
    eprintln!(
        "import report: {report:#}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(report["company"], "moved_test");
    assert_eq!(report["renamed_from"], "acme_test");
    resident_untouched(&fixture, destination);
    company_holds_its_history(&fixture, destination, "moved_test");
    // Core opens it: migrations agree, and the Documents login is provisioned.
    let org = fixture.open_cell(&runtime, destination, "moved_test");
    runtime.block_on(org.close());
    assert!(fixture
        .home(destination)
        .join("cells/moved_test/native-documents-database.url")
        .is_file());

    let config: toml::Value = toml::from_str(
        &std::fs::read_to_string(fixture.home(destination).join("companies/moved_test.toml"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(config["name"].as_str(), Some("moved_test"));
    let credentials = config["credentials"].as_table().unwrap();
    assert_eq!(
        credentials["model.inference.anthropic"].as_str(),
        Some(format!("infisical:/owner/model-connections/{CONNECTION_ID}/API_KEY").as_str()),
        "the Cloud relay becomes this owner's only Anthropic connection"
    );
    assert_eq!(
        credentials["resend.production"].as_str(),
        Some("infisical:/companies/moved_test/RESEND_API_KEY")
    );
    assert!(config.get("decision_model").is_none());
    assert!(!toml::to_string(&config)
        .unwrap()
        .contains("hosted-model-relay"));

    let plane = fixture.plane(destination);
    let count = |sql: &str| fixture.sql(&plane, sql).unwrap();
    assert_eq!(
        count("SELECT count(*) FROM restless_authority.records WHERE company = 'moved_test'"),
        "2"
    );
    assert_eq!(
        count("SELECT auth->>'token' FROM restless_authority.connections WHERE company = 'moved_test'"),
        "infisical:/companies/moved_test/CRM_TOKEN"
    );
    assert_eq!(count("SELECT count(*) FROM restless_authority.connection_grants WHERE company = 'moved_test'"), "1");
    assert_eq!(
        count(
            "SELECT count(*) FROM restless_authority.telegram_links WHERE company = 'moved_test'"
        ),
        "0"
    );
    assert_eq!(
        count(
            "SELECT count(*) FROM restless_authority.model_cooldowns WHERE company = 'moved_test'"
        ),
        "0"
    );
    assert_eq!(
        count("SELECT string_agg(account_id, ',') FROM restless_authority.owner_account_grants WHERE company = 'moved_test'"),
        "acc-dst-9",
        "a grant follows the same account here; one this owner lacks is reported"
    );
    assert_eq!(
        count("SELECT string_agg(split_part(reason, ':', 1), ',' ORDER BY reason) FROM restless_authority.owner_account_requests WHERE company = 'moved_test' AND state = 'open' AND requested_by = 'Restless'"),
        "custom.token,resend.production",
        "each key to add again is an Inbox card"
    );
    assert_eq!(report["inbox_cards"], 2);
    let text = report.to_string();
    assert!(
        text.contains("infisical:/companies/moved_test/RESEND_API_KEY"),
        "{text}"
    );
    assert!(text.contains("env:PLANTED_TOKEN"), "{text}");
    assert!(
        text.contains("acme_bot"),
        "the Telegram bot is listed to reconnect: {text}"
    );
    assert!(
        text.contains("eBay"),
        "the account this owner lacks is reported: {text}"
    );
    assert!(!text.contains(PLANTED));

    // Into an install with no company of that name, under its own name.
    let output = fixture.restless(fresh, &["company", "import", archive.to_str().unwrap()]);
    let report = json(&output, "import into a fresh install");
    assert_eq!(report["company"], "acme_test");
    company_holds_its_history(&fixture, fresh, "acme_test");
    let org = fixture.open_cell(&runtime, fresh, "acme_test");
    runtime.block_on(org.close());
    let config =
        std::fs::read_to_string(fixture.home(fresh).join("companies/acme_test.toml")).unwrap();
    assert!(!config.contains("model.inference.anthropic"), "{config}");
    assert!(
        report["setup"]
            .to_string()
            .contains("anthropic is not connected here"),
        "{report:#}"
    );
    // A second import of the same company is refused.
    let refused = fixture.restless(fresh, &["company", "import", archive.to_str().unwrap()]);
    assert!(!refused.status.success());
}
