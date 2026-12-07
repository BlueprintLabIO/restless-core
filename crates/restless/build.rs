//! Record the newest OrgIntel migration this release carries, so `restless company import`
//! can refuse an archive whose company database is newer than this install can open.

fn main() {
    let migrations = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("../restless-orgintel/migrations");
    println!("cargo:rerun-if-changed={}", migrations.display());
    let latest = std::fs::read_dir(&migrations)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter_map(|entry| {
                    let name = entry.file_name().into_string().ok()?;
                    name.strip_suffix(".sql")?
                        .split('_')
                        .next()?
                        .parse::<i64>()
                        .ok()
                })
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    println!("cargo:rustc-env=RESTLESS_ORGINTEL_LATEST_MIGRATION={latest}");
}
