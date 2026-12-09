//! Move one company between installs: `restless company export <company> <file>` and
//! `restless company import <file> [--as <company>]`.
//!
//! `appliance backup` copies a whole install and restores it in place of another. This copies one
//! company and adds it to an install that already runs others, so nothing install-wide travels:
//! not the owner's accounts, keys or model connections, and no secret value. What the company
//! holds does travel: its settings, its own database (chats, Work, Library, lessons, schedules),
//! its rows in the shared Authority database (approvals, receipts, records, tool connections),
//! its spend history, its computer's files, its kept files and its local tools' data.
//!
//! An archive is one tar file (mode 0600: it is the company's whole record). Its members, in order:
//!
//! - `restless-company-export.json`: what it holds, where it came from, every secret *name* the
//!   company refers to and every integration that is bound to the old install;
//! - `authority.json`: the company's Authority rows, table by table;
//! - `config/company.toml`, and the logo beside it when there is one;
//! - `cell-files.tar`: the plane's files for the company (spend ledger, usage), without its
//!   database credentials, which the destination makes afresh;
//! - `database.dump`: `pg_dump` of the company's own database;
//! - `volumes/company.tar`, `volumes/attachments.tar`, `tools/<tool>.tar`.
//!
//! Export never stops the plane or another company. While the company's computer is copied it is
//! stopped, as the owner's Stop does, so nothing starts it on demand; afterwards it is left as it
//! was. Import writes the company's configuration last: until then no running plane sees the
//! company, and a failed import removes what it made.
use super::*;

const FORMAT: &str = "restless.company-export.v1";
const MANIFEST: &str = "restless-company-export.json";
const AUTHORITY: &str = "authority.json";
const CONFIG: &str = "config/company.toml";
const CELL_FILES: &str = "cell-files.tar";
const DATABASE: &str = "database.dump";
const VOLUME: &str = "volumes/company.tar";
const ATTACHMENTS: &str = "volumes/attachments.tar";
const RELAY: &str = "hosted-model-relay:v1";
/// Plane files for a cell that are made afresh at the destination rather than carried.
const CELL_LOCAL: &[&str] = &[
    "database.url",
    "native-documents-database.url",
    "native-documents-database.rotation-pending.url",
    "native-documents-restart-required",
];
/// Whoever the Inbox shows asking for a key that did not travel.
const IMPORTER: &str = "Restless";

/// What happens to each Authority table's rows at the destination.
enum Carry {
    /// Inserted for the new company as they are.
    Move,
    /// `records`: renumbered from the destination's sequence, with references to them rewritten.
    Records,
    /// Bound to one of the owner's accounts, moved only when the destination owner has the same one.
    Account,
    /// Bound to the old install; reported, never inserted.
    Stay(&'static str),
}

fn carry(table: &str) -> Carry {
    match table {
        "records" => Carry::Records,
        "owner_account_grants" | "owner_account_requests" => Carry::Account,
        "telegram_links" | "telegram_deliveries" => {
            Carry::Stay("the Telegram bot is paired with the old address")
        }
        "hook_endpoints" => Carry::Stay("inbound webhooks are registered at the old address"),
        "company_machines" => Carry::Stay("lent computers are paired with the old install"),
        "model_cooldowns" => Carry::Stay("model refusals belong to the old connections"),
        "account_usage_samples" | "owner_account_uses" | "owner_account_notices" => {
            Carry::Stay("use of the old owner's accounts stays with those accounts")
        }
        _ => Carry::Move,
    }
}

/// Rows other tables refer to go first.
fn table_order(table: &str) -> (u8, &str) {
    match table {
        "connections" | "telegram_links" => (0, table),
        _ => (1, table),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportManifest {
    pub format: String,
    pub created_at_unix_seconds: u64,
    pub source: Source,
    pub company: String,
    /// The company was archived at the source; it is imported archived too.
    #[serde(default)]
    pub archived: bool,
    /// The logo's archive member, when the company has one.
    #[serde(default)]
    pub logo: Option<String>,
    /// The newest OrgIntel migration the company database has applied.
    pub orgintel_migration: i64,
    pub volume: bool,
    pub attachments: bool,
    #[serde(default)]
    pub tools: Vec<String>,
    /// Authority rows carried, by table.
    pub authority_rows: BTreeMap<String, usize>,
    /// Names of the secrets the company refers to. Never their values.
    pub secrets: Vec<SecretName>,
    /// Connections that are bound to the old install and need pointing at the new one.
    pub integrations: Vec<Integration>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub profile: String,
    pub resource_namespace: String,
    pub release: String,
    pub commit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct SecretName {
    /// Where the company uses it: a setting binding, or a tool connection.
    pub used_by: String,
    /// The reference: a scheme and a name, such as `infisical:/companies/acme/RESEND_API_KEY`.
    pub reference: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Integration {
    pub kind: String,
    pub detail: String,
    pub action: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct AuthorityExport {
    /// Every table in `restless_authority` with a `company` column, its rows for this company.
    tables: BTreeMap<String, Vec<Value>>,
    /// The owner accounts those rows name: identity only, never credentials.
    accounts: Vec<Value>,
    /// The install's GitHub Apps: identity and key reference only.
    github_apps: Vec<Value>,
}

use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct ExportReport {
    pub archive: String,
    pub bytes: u64,
    pub mode: &'static str,
    pub company: String,
    pub authority_rows: BTreeMap<String, usize>,
    pub volume: bool,
    pub attachments: bool,
    pub tools: Vec<String>,
    pub computer_stopped_for_copy: bool,
    pub secrets: Vec<SecretName>,
    pub integrations: Vec<Integration>,
}

#[derive(Debug, Serialize)]
pub struct ImportReport {
    pub company: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renamed_from: Option<String>,
    pub database: String,
    pub volumes: Vec<String>,
    pub authority_rows: BTreeMap<String, usize>,
    /// What the owner must do before the company runs as it did.
    pub setup: Vec<Integration>,
    /// Secret names the owner must enter again. Values never travel.
    pub secrets: Vec<SecretName>,
    /// Owner Inbox cards made for those secrets.
    pub inbox_cards: usize,
    /// What did not move, and why.
    pub not_moved: Vec<String>,
}

pub fn export(company: &str, output: PathBuf) -> Result<ExportReport> {
    let profile = MachineProfile::from_env()?;
    contract::load_release_environment()?;
    validate_name(company)?;
    let root = profile.state_root.clone();
    let admin_url = plane_database_url(&root)?.with_context(|| {
        format!(
            "{} has no orgintel.toml and RESTLESS_PLANE_DATABASE_URL is unset",
            root.display()
        )
    })?;
    let (config_path, archived) = {
        let active = root.join("companies").join(format!("{company}.toml"));
        let archived = root
            .join("archived-companies")
            .join(format!("{company}.toml"));
        if active.is_file() {
            (active, false)
        } else if archived.is_file() {
            (archived, true)
        } else {
            bail!("no company {company:?} in {}", root.display());
        }
    };
    let config_text = std::fs::read_to_string(&config_path)
        .with_context(|| format!("read {}", config_path.display()))?;
    let config: toml::Value =
        toml::from_str(&config_text).with_context(|| format!("parse {}", config_path.display()))?;
    let cell_url_path = root.join("cells").join(company).join("database.url");
    let cell_url = read_credential(&cell_url_path)
        .with_context(|| format!("{company} has no database of its own to export"))?;

    let output = absolute(&output)?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&output)
        .with_context(|| {
            format!(
                "create {} (an existing file is never replaced)",
                output.display()
            )
        })?;
    let mut partial = RemoveOnFailure(Some(output.clone()));
    let staging = Staging::beside(&output)?;
    let piece = staging.path.join("piece");

    let authority = read_authority(&admin_url, company)?;
    let orgintel_migration = psql(
        &cell_url,
        &format!(
            "SELECT coalesce(max(version), 0) FROM {}._sqlx_migrations WHERE success",
            ident(company)
        ),
        "read the company database's migration level",
    )?
    .parse::<i64>()
    .context("parse the company database's migration level")?;
    let cloud_people = cloud_people(&cell_url, company)?;
    let logo = config
        .get("logo")
        .and_then(toml::Value::as_str)
        .map(str::to_string);
    let logo_bytes = match &logo {
        Some(name) if !name.contains('/') && name.starts_with(&format!("{company}.logo-")) => {
            std::fs::read(root.join("companies").join(name)).ok()
        }
        _ => None,
    };
    let volume_name = profile.docker_volume_name(company);
    let attachments_name = attachments_volume_name(&profile, company);
    let volume = docker_ok(&["volume", "inspect", &volume_name])?;
    let attachments = docker_ok(&["volume", "inspect", &attachments_name])?;
    let tools = tool_data_volumes(&profile, company)?;

    let (secrets, mut integrations) = needs(company, &config, &authority);
    if cloud_people > 0 {
        integrations.push(Integration {
            kind: "people".into(),
            detail: format!("{cloud_people} people signed in through the old install's accounts"),
            action: "Invite them again in People.".into(),
        });
    }
    if !volume {
        integrations.push(Integration {
            kind: "files".into(),
            detail: format!("this host has no computer volume {volume_name}, so the company's computer files are not in the archive"),
            action: "If the company's computer ran elsewhere, copy its /company folder from there.".into(),
        });
    }
    if logo.is_some() && logo_bytes.is_none() {
        integrations.push(Integration {
            kind: "logo".into(),
            detail: "the logo file named in the settings is missing at the source".into(),
            action: "Upload the logo again in Company › Profile.".into(),
        });
    }
    let manifest = ExportManifest {
        format: FORMAT.into(),
        created_at_unix_seconds: unix_now(),
        source: Source {
            profile: profile.kind.as_str().into(),
            resource_namespace: profile.resource_namespace.clone(),
            release: env!("CARGO_PKG_VERSION").into(),
            commit: std::env::var("RESTLESS_SOURCE_COMMIT").ok(),
        },
        company: company.into(),
        archived,
        logo: logo_bytes
            .as_ref()
            .and(logo.as_ref())
            .map(|name| format!("config/{name}")),
        orgintel_migration,
        volume,
        attachments,
        tools: tools.clone(),
        authority_rows: authority
            .tables
            .iter()
            .filter(|(table, rows)| !rows.is_empty() && !matches!(carry(table), Carry::Stay(_)))
            .map(|(table, rows)| (table.clone(), rows.len()))
            .collect(),
        secrets: secrets.clone(),
        integrations: integrations.clone(),
    };

    let mut builder = tar::Builder::new(file);
    append_bytes(
        &mut builder,
        MANIFEST,
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    append_bytes(&mut builder, AUTHORITY, &serde_json::to_vec(&authority)?)?;
    append_bytes(&mut builder, CONFIG, config_text.as_bytes())?;
    if let (Some(member), Some(bytes)) = (&manifest.logo, &logo_bytes) {
        append_bytes(&mut builder, member, bytes)?;
    }
    write_cell_files(&root.join("cells").join(company), &piece)?;
    append_piece(&mut builder, &piece, CELL_FILES)?;
    pg_dump(&cell_url, &piece)?;
    append_piece(&mut builder, &piece, DATABASE)?;

    // The computer is stopped while its files are read. A running plane would start it again
    // on demand, so it is marked stopped by the owner meanwhile, exactly as Company › Computer ›
    // Stop marks it; a company the owner had already stopped stays as it was.
    let mut computer_stopped_for_copy = false;
    {
        let _held = OwnerStop::hold(&root, company)?;
        let computer = ComputerStopped::stop(&profile.docker_container_name(company))?;
        computer_stopped_for_copy = computer_stopped_for_copy || computer.restart;
        if volume {
            let image = helper_image(&profile, company)?;
            export_volume(&volume_name, &image, &piece)?;
            append_piece(&mut builder, &piece, VOLUME)?;
        }
        if attachments {
            let image = helper_image(&profile, company)?;
            export_volume(&attachments_name, &image, &piece)?;
            append_piece(&mut builder, &piece, ATTACHMENTS)?;
        }
        for tool in &tools {
            let image = helper_image(&profile, company)?;
            export_volume(&tool_volume_name(&profile, company, tool), &image, &piece)?;
            append_piece(&mut builder, &piece, &format!("tools/{tool}.tar"))?;
        }
        computer.restart()?;
    }
    let file = builder.into_inner()?;
    file.sync_all()?;
    let bytes = file.metadata()?.len();
    drop(file);
    partial.0 = None;
    Ok(ExportReport {
        archive: output.display().to_string(),
        bytes,
        mode: "0600",
        company: company.into(),
        authority_rows: manifest.authority_rows,
        volume,
        attachments,
        tools,
        computer_stopped_for_copy,
        secrets,
        integrations,
    })
}

pub fn import(archive: PathBuf, rename: Option<String>) -> Result<ImportReport> {
    let profile = MachineProfile::from_env()?;
    refuse_other_build_than_installed()?;
    contract::load_release_environment()?;
    let root = profile.state_root.clone();
    let admin_url = plane_database_url(&root)?.with_context(|| {
        format!(
            "{} has no orgintel.toml and RESTLESS_PLANE_DATABASE_URL is unset; install and start Restless here first",
            root.display()
        )
    })?;
    let archive = absolute(&archive)?;
    let file = File::open(&archive).with_context(|| format!("open {}", archive.display()))?;
    let mut reader = tar::Archive::new(file);
    let mut entries = reader.entries()?;

    let manifest: ExportManifest = serde_json::from_slice(&read_member(&mut entries, MANIFEST)?)
        .context("parse the export manifest")?;
    if manifest.format != FORMAT {
        bail!("unsupported company export format {:?}", manifest.format);
    }
    let source = manifest.company.clone();
    validate_name(&source)?;
    let target = rename.clone().unwrap_or_else(|| source.clone());
    validate_name(&target)?;
    if target.len() > 48 {
        bail!("{target:?} is longer than a company name may be (48 characters)");
    }
    for tool in &manifest.tools {
        validate_tool(tool)?;
    }
    let latest: i64 = env!("RESTLESS_ORGINTEL_LATEST_MIGRATION")
        .parse()
        .unwrap_or_default();
    if latest == 0 {
        bail!("this build does not know which company database version it can open");
    }
    if manifest.orgintel_migration > latest {
        bail!(
            "this archive comes from a newer Restless (company database version {}, this install opens up to {latest}); upgrade this install first",
            manifest.orgintel_migration
        );
    }
    let authority: AuthorityExport = serde_json::from_slice(&read_member(&mut entries, AUTHORITY)?)
        .context("parse the archived Authority rows")?;
    let config_text = String::from_utf8(read_member(&mut entries, CONFIG)?)
        .context("the archived settings are not text")?;
    let logo_bytes = match &manifest.logo {
        Some(member) => Some(read_member(&mut entries, member)?),
        None => None,
    };

    let namespace = profile.resource_namespace.clone();
    let cell = cell_object_name(&target, &namespace);
    let volume_name = profile.docker_volume_name(&target);
    let attachments_name = attachments_volume_name(&profile, &target);
    let tool_volumes: Vec<(String, String)> = manifest
        .tools
        .iter()
        .map(|tool| (tool.clone(), tool_volume_name(&profile, &target, tool)))
        .collect();

    // Nothing at the destination changes until every refusal check has passed.
    if manifest.volume || manifest.attachments || !manifest.tools.is_empty() {
        helper_image(&profile, &target)?;
    }
    let schema_ready = psql(
        &admin_url,
        "SELECT to_regclass('restless_authority.records') IS NOT NULL",
        "inspect the Authority database",
    )?;
    if schema_ready != "t" {
        bail!("this install's Authority database is not set up yet; start Restless here once, then import");
    }
    let mut found = Vec::new();
    for (path, what) in [
        (
            root.join("companies").join(format!("{target}.toml")),
            "a company",
        ),
        (
            root.join("archived-companies")
                .join(format!("{target}.toml")),
            "an archived company",
        ),
        (
            root.join("deleted-companies").join(&target),
            "a deleted company (its name stays retired)",
        ),
        (root.join("cells").join(&target), "company files"),
        (
            root.join("runtime-stopped").join(&target),
            "a stopped computer",
        ),
        (
            root.join("runtime-sleep").join(&target),
            "a sleeping computer",
        ),
    ] {
        if path.exists() {
            found.push(format!("{what} at {}", path.display()));
        }
    }
    if database_exists(&admin_url, &cell)? {
        found.push(format!("database {cell}"));
    }
    if role_exists(&admin_url, &cell)? {
        found.push(format!("database role {cell}"));
    }
    for volume in [&volume_name, &attachments_name]
        .into_iter()
        .chain(tool_volumes.iter().map(|(_, volume)| volume))
    {
        if docker_ok(&["volume", "inspect", volume])? {
            found.push(format!("volume {volume}"));
        }
    }
    let container = profile.docker_container_name(&target);
    if docker_ok(&["container", "inspect", &container])? {
        found.push(format!("container {container}"));
    }
    let tables = destination_tables(&admin_url)?;
    for table in tables.keys() {
        let count = psql(
            &admin_url,
            &format!(
                "SELECT count(*) FROM restless_authority.{} WHERE company = {}",
                ident(table),
                literal(&target)
            ),
            "look for existing Authority rows",
        )?;
        if count != "0" {
            found.push(format!("{count} Authority rows in {table}"));
        }
    }
    if !found.is_empty() {
        bail!(
            "refusing to import {target}: this install already has {}. Import it under another name with --as <name>",
            found.join(", ")
        );
    }

    // Settings: references that point at the old install are rewritten or reported.
    let mut config: toml::Value = toml::from_str(&config_text).context("parse the settings")?;
    let owner_connections = owner_model_connections(&root)?;
    let rewritten = rewrite_config(&mut config, &source, &target, &owner_connections);
    let mut setup = rewritten.setup;
    let mut secrets = rewritten.secrets;
    for integration in &manifest.integrations {
        if integration.kind != "model" && !setup.contains(integration) {
            setup.push(integration.clone());
        }
    }
    let logo_name = match (&manifest.logo, &logo_bytes) {
        (Some(member), Some(_)) => {
            let name = member.trim_start_matches("config/");
            let suffix = name
                .strip_prefix(&format!("{source}.logo-"))
                .context("the archived logo has an unexpected name")?;
            if suffix.contains('/') {
                bail!("the archived logo has an unexpected name");
            }
            Some(format!("{target}.logo-{suffix}"))
        }
        _ => None,
    };
    if let Some(table) = config.as_table_mut() {
        match &logo_name {
            Some(name) => {
                table.insert("logo".into(), toml::Value::String(name.clone()));
            }
            None => {
                table.remove("logo");
            }
        }
    }

    let staging = Staging::beside(&root)?;
    let piece = staging.path.join("piece");
    let mut made = Made {
        admin_url: admin_url.clone(),
        database: None,
        cell_dir: None,
        volumes: Vec::new(),
        files: Vec::new(),
        finished: false,
    };

    // The company's own database and login, as Core provisions a cell.
    let password = generate_password();
    let cell_url = with_endpoint(
        &admin_url,
        &format!("postgres://{cell}:{password}@localhost/{cell}"),
    )?;
    let cell_dir = root.join("cells").join(&target);
    std::fs::create_dir_all(cell_dir.parent().context("cells has no parent")?)?;
    std::fs::create_dir(&cell_dir).with_context(|| format!("create {}", cell_dir.display()))?;
    std::fs::set_permissions(&cell_dir, std::fs::Permissions::from_mode(0o700))?;
    made.cell_dir = Some(cell_dir.clone());
    made.database = Some(cell.clone());
    recreate_database(
        &admin_url,
        &cell,
        Some(&CellTarget {
            database: cell.clone(),
            role: cell.clone(),
            password,
        }),
    )?;
    private_write(&cell_dir.join("database.url"), cell_url.as_bytes())?;

    {
        let entry = next_entry(&mut entries, CELL_FILES)?;
        stream_to(entry, &piece)?;
        let mut files = tar::Archive::new(File::open(&piece)?);
        files.set_preserve_permissions(true);
        for file in files.entries()? {
            let mut file = file?;
            let path = file.path()?.into_owned();
            let top = path
                .components()
                .next()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .unwrap_or_default();
            if CELL_LOCAL.contains(&top.as_str()) {
                continue;
            }
            if !file.unpack_in(&cell_dir)? {
                bail!(
                    "the archived company files hold an unsafe path {}",
                    path.display()
                );
            }
        }
        std::fs::remove_file(&piece)?;
        if source != target {
            rename_spend(
                &cell_dir.join("spend").join("spend.jsonl"),
                &source,
                &target,
            )?;
        }
    }
    {
        let entry = next_entry(&mut entries, DATABASE)?;
        stream_to(entry, &piece)?;
        pg_restore(&cell_url, &piece)?;
        std::fs::remove_file(&piece)?;
    }
    if source != target {
        psql(
            &cell_url,
            &rename_schema_sql(&source, &target),
            "rename the company's schema",
        )?;
    }

    // Authority records take fresh numbers from this install; whatever names them follows.
    let records = authority.tables.get("records").cloned().unwrap_or_default();
    let record_ids = reserve_record_ids(&admin_url, &records)?;
    if !record_ids.is_empty() {
        psql(
            &cell_url,
            &rewrite_cell_record_ids_sql(&cell_url, &target, &record_ids)?,
            "renumber Authority references in the company database",
        )?;
    }

    let mut volumes = Vec::new();
    if manifest.volume {
        let entry = next_entry(&mut entries, VOLUME)?;
        stream_to(entry, &piece)?;
        let image = helper_image(&profile, &target)?;
        made.volumes.push(volume_name.clone());
        import_volume(&profile, &volume_name, &image, &piece, &[])?;
        std::fs::remove_file(&piece)?;
        volumes.push(volume_name.clone());
    }
    if manifest.attachments {
        let entry = next_entry(&mut entries, ATTACHMENTS)?;
        stream_to(entry, &piece)?;
        let image = helper_image(&profile, &target)?;
        made.volumes.push(attachments_name.clone());
        import_volume(&profile, &attachments_name, &image, &piece, &[])?;
        std::fs::remove_file(&piece)?;
        volumes.push(attachments_name.clone());
    }
    for (tool, volume) in &tool_volumes {
        let entry = next_entry(&mut entries, &format!("tools/{tool}.tar"))?;
        stream_to(entry, &piece)?;
        let image = helper_image(&profile, &target)?;
        made.volumes.push(volume.clone());
        import_volume(
            &profile,
            volume,
            &image,
            &piece,
            &[
                format!("io.restless.company={target}"),
                format!("io.restless.mcp-data={tool}"),
            ],
        )?;
        std::fs::remove_file(&piece)?;
        volumes.push(volume.clone());
    }

    // The Authority rows, in one transaction, with an Inbox card for each key to add again.
    let destination_accounts = destination_accounts(&admin_url)?;
    let plan = plan_authority(
        &authority,
        &tables,
        &source,
        &target,
        &record_ids,
        &destination_accounts,
    )?;
    let cards: Vec<&SecretName> = secrets
        .iter()
        .filter(|secret| {
            secret.used_by.starts_with("setting ") && !secret.used_by.contains("model.inference.")
        })
        .collect();
    let mut sql = String::from("BEGIN;\n");
    sql.push_str(&plan.sql);
    if tables.contains_key("owner_account_requests") {
        for secret in &cards {
            let binding = secret.used_by.trim_start_matches("setting ");
            let reason = format!(
                "{binding}: This company moved here from another Restless and its keys did not come with it. Add this key again in Company › Vault under the name {binding}."
            );
            sql.push_str(&format!(
                "INSERT INTO restless_authority.owner_account_requests (id, company, account_id, kind, abilities, reason, requested_by) VALUES ({}, {}, NULL, 'api', {}::jsonb, {}, {});\n",
                literal(&uuid::Uuid::new_v4().simple().to_string()),
                literal(&target),
                literal(r#"{"read":"allow","draft":"allow","act":"tell","spend":"ask","admin":"off"}"#),
                literal(&reason),
                literal(IMPORTER),
            ));
        }
    }
    sql.push_str("COMMIT;\n");
    psql(&admin_url, &sql, "insert the company's Authority rows")?;
    let inbox_cards = if tables.contains_key("owner_account_requests") {
        cards.len()
    } else {
        0
    };
    setup.extend(plan.setup);
    let mut not_moved = plan.not_moved;
    if logo_name.is_none() && manifest.logo.is_some() {
        not_moved.push("the logo".into());
    }

    // The settings last: from here a running plane sees the company.
    let directory = root.join(if manifest.archived {
        "archived-companies"
    } else {
        "companies"
    });
    std::fs::create_dir_all(&directory)?;
    if let (Some(name), Some(bytes)) = (&logo_name, &logo_bytes) {
        let logo_path = root.join("companies").join(name);
        std::fs::create_dir_all(root.join("companies"))?;
        private_write(&logo_path, bytes)?;
        made.files.push(logo_path);
    }
    let config_path = directory.join(format!("{target}.toml"));
    private_write(
        &config_path,
        toml::to_string_pretty(&config)
            .context("write the settings")?
            .as_bytes(),
    )?;
    made.done();

    secrets.sort();
    secrets.dedup();
    for secret in &manifest.secrets {
        let renamed = SecretName {
            used_by: secret.used_by.clone(),
            reference: rename_reference(&secret.reference, &source, &target),
        };
        if !secret.used_by.starts_with("setting ") && !secrets.contains(&renamed) {
            secrets.push(renamed);
        }
    }
    setup.sort();
    setup.dedup();
    Ok(ImportReport {
        company: target.clone(),
        renamed_from: (source != target).then_some(source),
        database: cell,
        volumes,
        authority_rows: plan.counts,
        setup,
        secrets,
        inbox_cards,
        not_moved,
    })
}

/// Print what the owner must do, for a person reading the terminal.
pub fn print_setup(report: &ImportReport) {
    if report.setup.is_empty() && report.secrets.is_empty() && report.not_moved.is_empty() {
        eprintln!(
            "{} is ready; nothing needs setting up again.",
            report.company
        );
        return;
    }
    eprintln!("\nBefore {} runs as it did:", report.company);
    for item in &report.setup {
        eprintln!("  - {}: {}", item.detail, item.action);
    }
    if !report.secrets.is_empty() {
        eprintln!("  Keys to enter again (values never travel):");
        for secret in &report.secrets {
            eprintln!("    - {} ({})", secret.reference, secret.used_by);
        }
    }
    for item in &report.not_moved {
        eprintln!("  - not moved: {item}");
    }
}

/// Everything the import made, removed again unless the import finished.
struct Made {
    admin_url: String,
    database: Option<String>,
    cell_dir: Option<PathBuf>,
    volumes: Vec<String>,
    files: Vec<PathBuf>,
    finished: bool,
}

impl Made {
    fn done(&mut self) {
        self.finished = true;
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        for volume in &self.volumes {
            let _ = docker_run_ok(&["volume", "rm", volume]);
        }
        for file in &self.files {
            let _ = std::fs::remove_file(file);
        }
        if let Some(dir) = &self.cell_dir {
            let _ = std::fs::remove_dir_all(dir);
        }
        if let Some(database) = &self.database {
            if let Ok(maintenance) = with_database(&self.admin_url, "postgres") {
                let _ = psql(
                    &maintenance,
                    &format!(
                        "DROP DATABASE IF EXISTS {0} WITH (FORCE);\nDROP ROLE IF EXISTS {0};\n",
                        ident(database)
                    ),
                    "remove the half-imported company database",
                );
            }
        }
    }
}

/// The owner-stop marker Core reads, held while the computer's files are copied.
struct OwnerStop(Option<PathBuf>);

impl OwnerStop {
    fn hold(root: &Path, company: &str) -> Result<Self> {
        let marker = root.join("runtime-stopped").join(company);
        if marker.exists() {
            return Ok(Self(None));
        }
        std::fs::create_dir_all(marker.parent().expect("marker has a parent"))?;
        std::fs::write(
            &marker,
            serde_json::json!({ "at": chrono::Utc::now().to_rfc3339(), "by": "company export" })
                .to_string(),
        )
        .with_context(|| format!("write {}", marker.display()))?;
        Ok(Self(Some(marker)))
    }
}

impl Drop for OwnerStop {
    fn drop(&mut self) {
        if let Some(marker) = self.0.take() {
            if std::fs::remove_file(&marker).is_err() {
                eprintln!(
                    "warning: could not remove {}; start the computer from Company › Computer",
                    marker.display()
                );
            }
        }
    }
}

fn ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn validate_tool(tool: &str) -> Result<()> {
    if tool.is_empty()
        || tool.len() > 120
        || !tool
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        || tool.starts_with('.')
    {
        bail!("{tool:?} is not a valid tool name");
    }
    Ok(())
}

/// Core's cell database and role name (`restless_engine::cell`), for this install's namespace.
fn cell_object_name(company: &str, namespace: &str) -> String {
    if namespace.is_empty() {
        return format!("restless_cell_{company}");
    }
    let namespace = namespace.replace('-', "_");
    let prefix = format!("restless_{namespace}_");
    let digest = format!("{:x}", Sha256::digest(format!("{namespace}:{company}")));
    let suffix = &digest[..8];
    let available = 63usize.saturating_sub(prefix.len() + suffix.len() + 1);
    let company = &company[..company.len().min(available)];
    format!("{prefix}{company}_{suffix}")
}

/// 48 characters with no URL-, shell- or SQL-significant ones, as Core makes cell passwords.
fn generate_password() -> String {
    const ALPHABET: &[u8] = b"abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut password = String::with_capacity(48);
    while password.len() < 48 {
        for byte in uuid::Uuid::new_v4().as_bytes() {
            // Rejection sampling keeps every character equally likely.
            if (*byte as usize) < 256 - 256 % ALPHABET.len() && password.len() < 48 {
                password.push(ALPHABET[*byte as usize % ALPHABET.len()] as char);
            }
        }
    }
    password
}

fn role_exists(admin_url: &str, role: &str) -> Result<bool> {
    let maintenance = with_database(admin_url, "postgres")?;
    Ok(psql(
        &maintenance,
        &format!("SELECT 1 FROM pg_roles WHERE rolname = {}", literal(role)),
        "inspect roles",
    )? == "1")
}

fn read_member<R: Read>(entries: &mut tar::Entries<'_, R>, name: &str) -> Result<Vec<u8>> {
    let mut entry = next_entry(entries, name)?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn json_query(url: &str, sql: &str, what: &str) -> Result<Value> {
    let text = psql(url, sql, what)?;
    serde_json::from_str(if text.is_empty() { "null" } else { &text })
        .with_context(|| format!("{what}: parse the result"))
}

/// Every Authority table with a `company` column, and its columns.
fn destination_tables(admin_url: &str) -> Result<BTreeMap<String, Vec<Column>>> {
    let rows = json_query(
        admin_url,
        "SELECT coalesce(json_agg(json_build_object('table', c.table_name, 'column', c.column_name, 'default', c.column_default) ORDER BY c.table_name, c.ordinal_position), '[]') \
         FROM information_schema.columns c JOIN information_schema.tables t \
           ON t.table_schema = c.table_schema AND t.table_name = c.table_name \
         WHERE c.table_schema = 'restless_authority' AND t.table_type = 'BASE TABLE' \
           AND c.table_name IN (SELECT table_name FROM information_schema.columns \
                                WHERE table_schema = 'restless_authority' AND column_name = 'company')",
        "list the Authority tables",
    )?;
    let mut tables: BTreeMap<String, Vec<Column>> = BTreeMap::new();
    for row in rows.as_array().into_iter().flatten() {
        let table = row["table"].as_str().unwrap_or_default().to_string();
        tables.entry(table).or_default().push(Column {
            name: row["column"].as_str().unwrap_or_default().to_string(),
            serial: row["default"]
                .as_str()
                .is_some_and(|value| value.starts_with("nextval(")),
        });
    }
    Ok(tables)
}

struct Column {
    name: String,
    serial: bool,
}

fn read_authority(admin_url: &str, company: &str) -> Result<AuthorityExport> {
    let mut export = AuthorityExport::default();
    let tables = destination_tables(admin_url)?;
    for (table, columns) in &tables {
        let order = if columns.iter().any(|column| column.name == "id") {
            " ORDER BY t.id"
        } else {
            ""
        };
        let rows = json_query(
            admin_url,
            &format!(
                "SELECT coalesce(json_agg(t{order}), '[]') FROM restless_authority.{} t WHERE t.company = {}",
                ident(table),
                literal(company)
            ),
            &format!("read {table}"),
        )?;
        export
            .tables
            .insert(table.clone(), rows.as_array().cloned().unwrap_or_default());
    }
    let mut accounts = BTreeSet::new();
    for table in ["owner_account_grants", "owner_account_requests"] {
        for row in export.tables.get(table).into_iter().flatten() {
            if let Some(id) = row["account_id"].as_str() {
                accounts.insert(id.to_string());
            }
        }
    }
    if !accounts.is_empty() {
        let list = accounts
            .iter()
            .map(|id| literal(id))
            .collect::<Vec<_>>()
            .join(",");
        export.accounts = json_query(
            admin_url,
            &format!(
                "SELECT coalesce(json_agg(json_build_object('id', id, 'kind', kind, 'label', label, 'provider', provider, 'identity_display', identity_display, 'identity_key', identity_key)), '[]') \
                 FROM restless_authority.owner_accounts WHERE id IN ({list})"
            ),
            "read the accounts the company was granted",
        )?
        .as_array()
        .cloned()
        .unwrap_or_default();
    }
    if psql(
        admin_url,
        "SELECT to_regclass('restless_authority.github_apps') IS NOT NULL",
        "look for GitHub Apps",
    )? == "t"
    {
        export.github_apps = json_query(
            admin_url,
            "SELECT coalesce(json_agg(json_build_object('slug', slug, 'owner_login', owner_login, 'key_reference', key_reference)), '[]') FROM restless_authority.github_apps",
            "read GitHub Apps",
        )?
        .as_array()
        .cloned()
        .unwrap_or_default();
    }
    Ok(export)
}

/// People who reached the company through the source install's identity provider. Their
/// sign-ins do not move.
fn cloud_people(cell_url: &str, company: &str) -> Result<u64> {
    let table = format!("{company}.human_principal_actor_bindings");
    if psql(
        cell_url,
        &format!("SELECT to_regclass({}) IS NOT NULL", literal(&table)),
        "look for signed-in people",
    )? != "t"
    {
        return Ok(0);
    }
    psql(
        cell_url,
        &format!(
            "SELECT count(*) FROM {}.human_principal_actor_bindings WHERE membership_role <> 'owner'",
            ident(company)
        ),
        "count signed-in people",
    )?
    .parse()
    .context("count signed-in people")
}

const REFERENCE_SCHEMES: &[&str] = &[
    "infisical:",
    "env:",
    "omp-oauth:",
    "plane-file:",
    "hosted-model-relay:",
];

fn is_reference(value: &str) -> bool {
    REFERENCE_SCHEMES
        .iter()
        .any(|scheme| value.starts_with(scheme))
}

fn collect_references(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::String(text) if is_reference(text) => {
            out.insert(text.clone());
        }
        Value::Array(items) => items.iter().for_each(|item| collect_references(item, out)),
        Value::Object(map) => map.values().for_each(|item| collect_references(item, out)),
        _ => {}
    }
}

fn owner_connection_reference(reference: &str) -> bool {
    reference.starts_with("omp-oauth:")
        || reference.starts_with("infisical:/owner/model-connections/")
}

/// The secret names and old-install bindings a company has, from its settings and Authority rows.
fn needs(
    company: &str,
    config: &toml::Value,
    authority: &AuthorityExport,
) -> (Vec<SecretName>, Vec<Integration>) {
    let mut secrets = BTreeSet::new();
    let mut integrations = BTreeSet::new();
    if let Some(credentials) = config.get("credentials").and_then(toml::Value::as_table) {
        for (binding, reference) in credentials {
            let Some(reference) = reference.as_str() else {
                continue;
            };
            if reference == RELAY || owner_connection_reference(reference) {
                let provider = binding
                    .strip_prefix("model.inference.")
                    .unwrap_or(binding.as_str());
                integrations.insert(Integration {
                    kind: "model".into(),
                    detail: if reference == RELAY {
                        format!("{provider} models came through the Cloud's hosted model relay")
                    } else {
                        format!("{provider} models used the old owner's {provider} connection")
                    },
                    action: format!("Connect {provider} in Company › Intelligence."),
                });
            } else {
                secrets.insert(SecretName {
                    used_by: format!("setting {binding}"),
                    reference: reference.into(),
                });
            }
        }
    }
    if let Some(harnesses) = config
        .get("native_harnesses")
        .and_then(toml::Value::as_table)
    {
        for (name, harness) in harnesses {
            if let Some(reference) = harness
                .get("credential_reference")
                .and_then(toml::Value::as_str)
            {
                secrets.insert(SecretName {
                    used_by: format!("{name} sign-in"),
                    reference: reference.into(),
                });
            }
        }
    }
    for row in authority.tables.get("connections").into_iter().flatten() {
        let name = row["name"].as_str().unwrap_or("a tool");
        let mut references = BTreeSet::new();
        collect_references(&row["auth"], &mut references);
        collect_references(&row["env"], &mut references);
        for reference in references {
            if reference.starts_with("plane-file:") {
                integrations.insert(Integration {
                    kind: "tool".into(),
                    detail: format!("the tool connection {name} was signed in on the old install"),
                    action: format!("Sign in to {name} again in Apps."),
                });
            } else {
                secrets.insert(SecretName {
                    used_by: format!("tool connection {name}"),
                    reference,
                });
            }
        }
    }
    for table in ["airwallex_connections", "legal_profiles"] {
        for row in authority.tables.get(table).into_iter().flatten() {
            let mut references = BTreeSet::new();
            collect_references(row, &mut references);
            for reference in references {
                secrets.insert(SecretName {
                    used_by: table.replace('_', " "),
                    reference,
                });
            }
        }
    }
    for row in authority.tables.get("telegram_links").into_iter().flatten() {
        integrations.insert(Integration {
            kind: "telegram".into(),
            detail: format!(
                "the Telegram bot @{} answers the old install",
                row["bot_username"].as_str().unwrap_or("?")
            ),
            action: "Connect Telegram again in Settings once the old company is stopped.".into(),
        });
        if let Some(reference) = row["token_reference"].as_str() {
            secrets.insert(SecretName {
                used_by: "Telegram bot".into(),
                reference: reference.into(),
            });
        }
    }
    for row in authority.tables.get("hook_endpoints").into_iter().flatten() {
        let provider = row["provider"].as_str().unwrap_or("a service");
        integrations.insert(Integration {
            kind: "webhook".into(),
            detail: format!("{provider} sends events to the old install's address"),
            action: format!("Reconnect {provider} in Apps so it sends to this install."),
        });
    }
    for row in authority
        .tables
        .get("company_machines")
        .into_iter()
        .flatten()
    {
        integrations.insert(Integration {
            kind: "computer".into(),
            detail: format!(
                "the company used the lent computer {}",
                row["machine_id"].as_str().unwrap_or("?")
            ),
            action: "Pair the computer with this install and lend it again in Company › Computer."
                .into(),
        });
    }
    for app in &authority.github_apps {
        integrations.insert(Integration {
            kind: "github".into(),
            detail: format!(
                "the GitHub App {} (owner {}) belongs to the old install",
                app["slug"].as_str().unwrap_or("?"),
                app["owner_login"].as_str().unwrap_or("?")
            ),
            action: "Connect GitHub again in Settings › Accounts if the company uses it.".into(),
        });
    }
    let _ = company;
    (
        secrets.into_iter().collect(),
        integrations.into_iter().collect(),
    )
}

#[derive(Deserialize)]
struct OwnerConnections {
    #[serde(default)]
    connections: Vec<OwnerConnection>,
}

#[derive(Deserialize, Clone)]
struct OwnerConnection {
    id: String,
    label: String,
    provider: String,
    #[serde(default)]
    kind: String,
}

impl OwnerConnection {
    /// Core's `model_connections::owner_connection_reference`.
    fn reference(&self) -> String {
        if self.kind == "oauth" {
            format!("omp-oauth:{}@{}", self.provider, self.id)
        } else {
            format!("infisical:/owner/model-connections/{}/API_KEY", self.id)
        }
    }
}

fn owner_model_connections(root: &Path) -> Result<Vec<OwnerConnection>> {
    match std::fs::read(root.join("owner-model-connections.json")) {
        Ok(bytes) => Ok(serde_json::from_slice::<OwnerConnections>(&bytes)
            .context("parse owner-model-connections.json")?
            .connections),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error).context("read owner-model-connections.json"),
    }
}

/// The destination owner's one connection for a provider. Two or more is a choice for the owner.
fn only_connection<'a>(
    connections: &'a [OwnerConnection],
    provider: &str,
) -> Option<&'a OwnerConnection> {
    let mut matching = connections
        .iter()
        .filter(|connection| connection.provider == provider);
    let first = matching.next()?;
    matching.next().is_none().then_some(first)
}

fn rename_reference(reference: &str, source: &str, target: &str) -> String {
    if source == target {
        return reference.to_string();
    }
    for prefix in [
        "infisical:/companies/",
        "infisical:/restless/",
        "plane-file:",
    ] {
        if let Some(rest) = reference.strip_prefix(prefix) {
            if let Some(tail) = rest.strip_prefix(&format!("{source}/")) {
                return format!("{prefix}{target}/{tail}");
            }
        }
    }
    reference.to_string()
}

struct RewrittenConfig {
    setup: Vec<Integration>,
    secrets: Vec<SecretName>,
}

/// Point the settings at this install: the name, model connections (the Cloud relay and the old
/// owner's connections become this owner's only connection for the provider, or none), and the
/// company's own secret paths under a new name.
fn rewrite_config(
    config: &mut toml::Value,
    source: &str,
    target: &str,
    connections: &[OwnerConnection],
) -> RewrittenConfig {
    let mut setup = Vec::new();
    let mut secrets = Vec::new();
    let Some(table) = config.as_table_mut() else {
        return RewrittenConfig { setup, secrets };
    };
    table.insert("name".into(), toml::Value::String(target.into()));
    if let Some(credentials) = table
        .get_mut("credentials")
        .and_then(toml::Value::as_table_mut)
    {
        let bindings: Vec<String> = credentials.keys().cloned().collect();
        for binding in bindings {
            let Some(reference) = credentials[&binding].as_str().map(str::to_string) else {
                continue;
            };
            if reference == RELAY || owner_connection_reference(&reference) {
                let provider = binding
                    .strip_prefix("model.inference.")
                    .unwrap_or(binding.as_str())
                    .to_string();
                let was = if reference == RELAY {
                    "the Cloud's hosted model relay".to_string()
                } else {
                    format!("the old owner's {provider} connection")
                };
                match only_connection(connections, &provider) {
                    Some(connection) => {
                        credentials
                            .insert(binding.clone(), toml::Value::String(connection.reference()));
                        setup.push(Integration {
                            kind: "model".into(),
                            detail: format!("{provider} models came through {was}; they now use your connection {}", connection.label),
                            action: "Check the model in Company › Intelligence.".into(),
                        });
                    }
                    None => {
                        credentials.remove(&binding);
                        setup.push(Integration {
                            kind: "model".into(),
                            detail: format!("{provider} models came through {was}; {provider} is not connected here"),
                            action: format!("Connect {provider} in Company › Intelligence."),
                        });
                    }
                }
            } else {
                let renamed = rename_reference(&reference, source, target);
                if renamed != reference {
                    credentials.insert(binding.clone(), toml::Value::String(renamed.clone()));
                }
                secrets.push(SecretName {
                    used_by: format!("setting {binding}"),
                    reference: renamed,
                });
            }
        }
    }
    if table.get("decision_model").and_then(toml::Value::as_str) == Some("included") {
        table.remove("decision_model");
        setup.push(Integration {
            kind: "model".into(),
            detail: "the decision model was the Cloud's included one".into(),
            action: "Choose a decision model in Company › Intelligence, or leave it off.".into(),
        });
    }
    if let Some(agents) = table
        .get_mut("agent_intelligence")
        .and_then(toml::Value::as_table_mut)
    {
        let names: Vec<String> = agents.keys().cloned().collect();
        for name in names {
            let Some(connection) = agents[&name]
                .get("connection")
                .and_then(toml::Value::as_str)
                .map(str::to_string)
            else {
                continue;
            };
            // `account:<provider>@<id>` and the harness forms name one of the old owner's
            // connections by id.
            let route = [
                "account:",
                "account-harness:codex:",
                "account-harness:claude-agent:",
            ]
            .iter()
            .find_map(|prefix| {
                connection
                    .strip_prefix(prefix)
                    .map(|route| (*prefix, route))
            });
            let Some((prefix, route)) = route else {
                continue;
            };
            let Some((provider, _)) = route.split_once('@') else {
                continue;
            };
            match only_connection(connections, provider) {
                Some(mine) => {
                    if let Some(entry) = agents.get_mut(&name).and_then(toml::Value::as_table_mut) {
                        entry.insert(
                            "connection".into(),
                            toml::Value::String(format!("{prefix}{provider}@{}", mine.id)),
                        );
                    }
                }
                None => {
                    agents.remove(&name);
                    setup.push(Integration {
                        kind: "model".into(),
                        detail: format!("{name} had its own {provider} connection; it now uses the company's model"),
                        action: format!("Give {name} a model again in Company › Intelligence if it needs its own."),
                    });
                }
            }
        }
    }
    if let Some(harnesses) = table
        .get_mut("native_harnesses")
        .and_then(toml::Value::as_table_mut)
    {
        for (name, harness) in harnesses.iter_mut() {
            let Some(entry) = harness.as_table_mut() else {
                continue;
            };
            let Some(reference) = entry
                .get("credential_reference")
                .and_then(toml::Value::as_str)
                .map(str::to_string)
            else {
                continue;
            };
            if reference == RELAY || owner_connection_reference(&reference) {
                entry.remove("credential_reference");
                setup.push(Integration {
                    kind: "model".into(),
                    detail: format!("the {name} sign-in belonged to the old install"),
                    action: format!("Sign in to {name} again in Company › Intelligence."),
                });
            } else {
                secrets.push(SecretName {
                    used_by: format!("{name} sign-in"),
                    reference: rename_reference(&reference, source, target),
                });
            }
        }
    }
    RewrittenConfig { setup, secrets }
}

/// Rewrite `company_id` in the spend ledger, so the history counts toward the new name.
fn rename_spend(path: &Path, source: &str, target: &str) -> Result<()> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).with_context(|| format!("read {}", path.display())),
    };
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let mut value: Value = serde_json::from_str(line)
            .with_context(|| format!("parse a spend record in {}", path.display()))?;
        rename_key(&mut value, "company_id", source, target);
        out.push_str(&serde_json::to_string(&value)?);
        out.push('\n');
    }
    private_write(path, out.as_bytes())
}

fn rename_key(value: &mut Value, key: &str, source: &str, target: &str) {
    match value {
        Value::Object(map) => {
            for (name, item) in map.iter_mut() {
                if name == key && item.as_str() == Some(source) {
                    *item = Value::String(target.into());
                } else {
                    rename_key(item, key, source, target);
                }
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| rename_key(item, key, source, target)),
        _ => {}
    }
}

fn rename_strings(value: &mut Value, source: &str, target: &str) {
    match value {
        Value::String(text) if is_reference(text) => {
            *text = rename_reference(text, source, target);
        }
        Value::Object(map) => map
            .values_mut()
            .for_each(|item| rename_strings(item, source, target)),
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| rename_strings(item, source, target)),
        _ => {}
    }
}

/// Set to import with a build other than the installed Restless, knowing the installed one must
/// open the company: development installs, mostly.
const IMPORT_WITH_ANY_BUILD_ENV: &str = "RESTLESS_IMPORT_WITH_ANY_BUILD";

/// The installed Restless opens the imported company, so it is the one that must judge whether it
/// can: its database version, its company image (release.env beside its binary). On 8 Dec a newer
/// development build imported three companies the installed Core then could not open, and found
/// no company image because only the installed release names one.
fn refuse_other_build_than_installed() -> Result<()> {
    let layout = super::super::Layout::discover()?;
    let Ok(installed) = layout.current.canonicalize() else {
        return Ok(()); // Nothing installed by the appliance: this build is all there is.
    };
    let running = std::env::current_exe()
        .and_then(|exe| exe.canonicalize())
        .context("find this program")?;
    if running.starts_with(&installed) || std::env::var_os(IMPORT_WITH_ANY_BUILD_ENV).is_some() {
        return Ok(());
    }
    bail!(
        "this is not the installed Restless ({}), which is the one that will open the company; run `restless company import` from the installed release, update it first if the archive is newer, or set {IMPORT_WITH_ANY_BUILD_ENV}=1 to import with this build anyway",
        installed.display()
    )
}

/// The schema is the company's name. Functions pinned to the old name follow it.
fn rename_schema_sql(source: &str, target: &str) -> String {
    format!(
        "BEGIN;\n\
         ALTER SCHEMA {source_ident} RENAME TO {target_ident};\n\
         DO $restless$\n\
         DECLARE f record;\n\
         BEGIN\n\
           FOR f IN SELECT p.oid::regprocedure AS signature FROM pg_proc p\n\
               JOIN pg_namespace n ON n.oid = p.pronamespace\n\
              WHERE n.nspname = {target_literal}\n\
                AND EXISTS (SELECT 1 FROM unnest(coalesce(p.proconfig, '{{}}')) setting WHERE setting LIKE 'search_path=%')\n\
           LOOP\n\
             EXECUTE format('ALTER FUNCTION %s SET search_path TO %I, pg_catalog, pg_temp', f.signature, {target_literal});\n\
           END LOOP;\n\
         END\n\
         $restless$;\n\
         COMMIT;\n",
        source_ident = ident(source),
        target_ident = ident(target),
        target_literal = literal(target),
    )
}

/// Take one fresh `records` id per archived record, in the archived order.
fn reserve_record_ids(admin_url: &str, records: &[Value]) -> Result<BTreeMap<i64, i64>> {
    let mut old: Vec<i64> = records
        .iter()
        .filter_map(|row| row["id"].as_i64())
        .collect();
    if old.len() != records.len() {
        bail!("an archived Authority record has no id");
    }
    old.sort_unstable();
    if old.is_empty() {
        return Ok(BTreeMap::new());
    }
    let fresh = json_query(
        admin_url,
        &format!(
            "SELECT json_agg(n ORDER BY n) FROM (SELECT nextval(pg_get_serial_sequence('restless_authority.records', 'id')) AS n FROM generate_series(1, {})) ids",
            old.len()
        ),
        "number the imported Authority records",
    )?;
    let fresh: Vec<i64> = fresh
        .as_array()
        .context("no record numbers")?
        .iter()
        .filter_map(Value::as_i64)
        .collect();
    if fresh.len() != old.len() {
        bail!("could not number the imported Authority records");
    }
    Ok(old.into_iter().zip(fresh).collect())
}

/// References to Authority records inside the company database: `authority_record_id` columns,
/// and the same keys in event bodies.
fn rewrite_cell_record_ids_sql(
    cell_url: &str,
    schema: &str,
    ids: &BTreeMap<i64, i64>,
) -> Result<String> {
    let columns = json_query(
        cell_url,
        &format!(
            "SELECT coalesce(json_agg(json_build_object('table', table_name, 'column', column_name)), '[]') \
             FROM information_schema.columns c \
             WHERE table_schema = {} AND column_name LIKE '%authority_record_id' AND data_type = 'text' \
               AND EXISTS (SELECT 1 FROM information_schema.tables t WHERE t.table_schema = c.table_schema AND t.table_name = c.table_name AND t.table_type = 'BASE TABLE')",
            literal(schema)
        ),
        "find references to Authority records",
    )?;
    let events = psql(
        cell_url,
        &format!(
            "SELECT to_regclass({}) IS NOT NULL",
            literal(&format!("{schema}.events"))
        ),
        "look for company events",
    )? == "t";
    let map: serde_json::Map<String, Value> = ids
        .iter()
        .map(|(old, new)| (old.to_string(), Value::String(new.to_string())))
        .collect();
    let schema_ident = ident(schema);
    let mut sql = format!(
        "BEGIN;\nCREATE TEMP TABLE restless_record_map (old TEXT PRIMARY KEY, new TEXT NOT NULL) ON COMMIT DROP;\n\
         INSERT INTO restless_record_map SELECT key, value FROM jsonb_each_text({}::jsonb);\n",
        literal(&Value::Object(map).to_string())
    );
    // Some of these tables refuse updates by trigger (immutable history); the renumbering is a
    // move, not an edit, so their own triggers stand aside for it.
    for column in columns.as_array().into_iter().flatten() {
        let table = ident(column["table"].as_str().unwrap_or_default());
        let name = ident(column["column"].as_str().unwrap_or_default());
        sql.push_str(&format!(
            "ALTER TABLE {schema_ident}.{table} DISABLE TRIGGER USER;\n\
             UPDATE {schema_ident}.{table} t SET {name} = m.new FROM restless_record_map m WHERE t.{name} = m.old;\n\
             ALTER TABLE {schema_ident}.{table} ENABLE TRIGGER USER;\n"
        ));
    }
    if events {
        sql.push_str(&format!(
            "ALTER TABLE {schema_ident}.events DISABLE TRIGGER USER;\n"
        ));
        for key in ["authority_record_id", "granted_by_authority_record_id"] {
            sql.push_str(&format!(
                "UPDATE {schema_ident}.events e SET body = jsonb_set(e.body, ARRAY[{key}], \
                   CASE jsonb_typeof(e.body -> {key}) WHEN 'number' THEN to_jsonb(m.new::bigint) ELSE to_jsonb(m.new) END) \
                 FROM restless_record_map m WHERE e.body ? {key} AND e.body ->> {key} = m.old;\n",
                key = literal(key)
            ));
        }
        sql.push_str(&format!(
            "ALTER TABLE {schema_ident}.events ENABLE TRIGGER USER;\n"
        ));
    }
    sql.push_str("COMMIT;\n");
    Ok(sql)
}

fn rewrite_record_refs(value: &mut Value, ids: &BTreeMap<i64, i64>) {
    match value {
        Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                if key.ends_with("record_id") {
                    match item {
                        Value::Number(number) => {
                            if let Some(new) = number.as_i64().and_then(|old| ids.get(&old)) {
                                *item = Value::from(*new);
                            }
                            continue;
                        }
                        Value::String(text) => {
                            if let Some(new) =
                                text.parse::<i64>().ok().and_then(|old| ids.get(&old))
                            {
                                *item = Value::String(new.to_string());
                            }
                            continue;
                        }
                        _ => {}
                    }
                }
                rewrite_record_refs(item, ids);
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| rewrite_record_refs(item, ids)),
        _ => {}
    }
}

fn destination_accounts(admin_url: &str) -> Result<Vec<Value>> {
    if psql(
        admin_url,
        "SELECT to_regclass('restless_authority.owner_accounts') IS NOT NULL",
        "look for owner accounts",
    )? != "t"
    {
        return Ok(Vec::new());
    }
    Ok(json_query(
        admin_url,
        "SELECT coalesce(json_agg(json_build_object('id', id, 'kind', kind, 'provider', provider, 'identity_key', identity_key)), '[]') FROM restless_authority.owner_accounts",
        "read this owner's accounts",
    )?
    .as_array()
    .cloned()
    .unwrap_or_default())
}

struct AuthorityPlan {
    sql: String,
    counts: BTreeMap<String, usize>,
    setup: Vec<Integration>,
    not_moved: Vec<String>,
}

fn plan_authority(
    authority: &AuthorityExport,
    destination: &BTreeMap<String, Vec<Column>>,
    source: &str,
    target: &str,
    record_ids: &BTreeMap<i64, i64>,
    destination_accounts: &[Value],
) -> Result<AuthorityPlan> {
    // An archived account is the same one here when kind, provider and identity agree.
    let mut account_map: BTreeMap<String, String> = BTreeMap::new();
    let mut account_labels: BTreeMap<String, String> = BTreeMap::new();
    for account in &authority.accounts {
        let id = account["id"].as_str().unwrap_or_default().to_string();
        account_labels.insert(
            id.clone(),
            format!(
                "{} ({})",
                account["label"].as_str().unwrap_or("an account"),
                account["kind"].as_str().unwrap_or("?")
            ),
        );
        if account["identity_key"].is_null() {
            continue;
        }
        let same: Vec<&Value> = destination_accounts
            .iter()
            .filter(|mine| {
                mine["kind"] == account["kind"]
                    && mine["provider"] == account["provider"]
                    && mine["identity_key"] == account["identity_key"]
            })
            .collect();
        if let [mine] = same.as_slice() {
            if let Some(mine) = mine["id"].as_str() {
                account_map.insert(id, mine.to_string());
            }
        }
    }

    let mut sql = String::new();
    let mut counts = BTreeMap::new();
    let mut setup = Vec::new();
    let mut not_moved = Vec::new();
    let mut tables: Vec<&String> = authority.tables.keys().collect();
    tables.sort_by_key(|table| table_order(table));
    for table in tables {
        let rows = &authority.tables[table];
        if rows.is_empty() {
            continue;
        }
        let mut rows = rows.clone();
        match carry(table) {
            Carry::Stay(why) => {
                not_moved.push(format!("{} {table} rows: {why}", rows.len()));
                continue;
            }
            Carry::Records => {
                for row in &mut rows {
                    let old = row["id"]
                        .as_i64()
                        .context("an Authority record has no id")?;
                    row["id"] = Value::from(record_ids[&old]);
                }
            }
            Carry::Account => {
                let mut kept = Vec::new();
                for mut row in rows {
                    match row["account_id"].as_str().map(str::to_string) {
                        None => kept.push(row),
                        Some(old) => {
                            match account_map.get(&old) {
                                Some(mine) => {
                                    row["account_id"] = Value::String(mine.clone());
                                    kept.push(row);
                                }
                                None => {
                                    let label = account_labels
                                        .get(&old)
                                        .cloned()
                                        .unwrap_or_else(|| "an account".into());
                                    if table == "owner_account_grants" {
                                        setup.push(Integration {
                                        kind: "account".into(),
                                        detail: format!("the company was granted {label}, which this owner does not have"),
                                        action: "Add the account in Settings › Accounts and grant it to the company.".into(),
                                    });
                                    }
                                    not_moved.push(format!("a {table} row for {label}: the account is not on this install"));
                                }
                            }
                        }
                    }
                }
                rows = kept;
            }
            Carry::Move => {}
        }
        if rows.is_empty() {
            continue;
        }
        let Some(columns) = destination.get(table) else {
            not_moved.push(format!(
                "{} {table} rows: this install has no such table (it is older)",
                rows.len()
            ));
            continue;
        };
        let mut source_columns = BTreeSet::new();
        for row in &mut rows {
            row["company"] = Value::String(target.into());
            rename_strings(row, source, target);
            rewrite_record_refs(row, record_ids);
            if let Some(object) = row.as_object() {
                source_columns.extend(object.keys().cloned());
            }
        }
        let keep_serial = matches!(carry(table), Carry::Records);
        let names: Vec<&str> = columns
            .iter()
            .filter(|column| source_columns.contains(&column.name))
            .filter(|column| keep_serial || !column.serial)
            .map(|column| column.name.as_str())
            .collect();
        for column in &source_columns {
            if !columns.iter().any(|mine| &mine.name == column)
                && rows.iter().any(|row| !row[column.as_str()].is_null())
            {
                not_moved.push(format!(
                    "{table}.{column}: this install has no such field (it is older)"
                ));
            }
        }
        let list = names
            .iter()
            .map(|name| ident(name))
            .collect::<Vec<_>>()
            .join(", ");
        let payload = Value::Array(rows.clone()).to_string();
        let tag = format!("restless_{}", uuid::Uuid::new_v4().simple());
        if payload.contains(&format!("${tag}$")) {
            bail!("could not quote the {table} rows");
        }
        sql.push_str(&format!(
            "INSERT INTO restless_authority.{table_ident} ({list}) SELECT {list} FROM json_populate_recordset(NULL::restless_authority.{table_ident}, ${tag}${payload}${tag}$::json);\n",
            table_ident = ident(table),
        ));
        counts.insert(table.clone(), rows.len());
    }
    Ok(AuthorityPlan {
        sql,
        counts,
        setup,
        not_moved,
    })
}

/// The plane's files for one company, without what the destination makes afresh.
fn write_cell_files(dir: &Path, destination: &Path) -> Result<()> {
    let mut builder = tar::Builder::new(File::create(destination)?);
    builder.follow_symlinks(false);
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
            let entry = entry?;
            let name = entry.file_name();
            if CELL_LOCAL.iter().any(|local| name == *local) {
                continue;
            }
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                builder.append_dir_all(&name, entry.path())?;
            } else if file_type.is_file() {
                builder.append_path_with_name(entry.path(), &name)?;
            }
        }
    }
    builder.into_inner()?.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_names_match_core() {
        assert_eq!(cell_object_name("aris", ""), "restless_cell_aris");
        let dev = cell_object_name("aris", "dev42");
        assert!(dev.starts_with("restless_dev42_aris_") && dev.len() <= 63);
    }

    #[test]
    fn the_cloud_relay_becomes_this_owners_only_connection_or_nothing() {
        let mut config: toml::Value = toml::from_str(
            r#"
name = "acme"
model = "anthropic/claude"
decision_model = "included"
[credentials]
"model.inference.anthropic" = "hosted-model-relay:v1"
"model.inference.openai" = "hosted-model-relay:v1"
"resend.production" = "infisical:/companies/acme/RESEND_API_KEY"
"#,
        )
        .unwrap();
        let mine = vec![OwnerConnection {
            id: "abc".into(),
            label: "My Anthropic".into(),
            provider: "anthropic".into(),
            kind: "api_key".into(),
        }];
        let rewritten = rewrite_config(&mut config, "acme", "acme2", &mine);
        let credentials = config["credentials"].as_table().unwrap();
        assert_eq!(
            credentials["model.inference.anthropic"].as_str(),
            Some("infisical:/owner/model-connections/abc/API_KEY")
        );
        assert!(!credentials.contains_key("model.inference.openai"));
        assert_eq!(
            credentials["resend.production"].as_str(),
            Some("infisical:/companies/acme2/RESEND_API_KEY")
        );
        assert!(config.get("decision_model").is_none());
        assert_eq!(config["name"].as_str(), Some("acme2"));
        assert!(!config.to_string().contains(RELAY));
        assert_eq!(rewritten.secrets.len(), 1);
        assert!(rewritten
            .setup
            .iter()
            .any(|item| item.detail.contains("openai is not connected")));
    }

    #[test]
    fn record_references_follow_their_new_numbers() {
        let ids = BTreeMap::from([(7, 1007), (8, 1008)]);
        let mut body = serde_json::json!({
            "handover_record_id": 7,
            "nested": {"authority_record_id": "8", "case_record_id": "8b1f"},
            "other_id": 7
        });
        rewrite_record_refs(&mut body, &ids);
        assert_eq!(body["handover_record_id"], 1007);
        assert_eq!(body["nested"]["authority_record_id"], "1008");
        assert_eq!(body["nested"]["case_record_id"], "8b1f");
        assert_eq!(body["other_id"], 7);
    }
}
