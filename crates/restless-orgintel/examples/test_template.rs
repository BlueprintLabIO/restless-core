//! Migrate the test template: spare company schemas `<prefix>_0` .. `<prefix>_<n-1>` in the
//! database the first argument names, which the qualify check then copies for every test
//! (.config/nextest/own-database.sh). The prefix is RESTLESS_TEST_SCHEMA_TEMPLATE; `OrgIntel::ensure`
//! hands the spares to a test's first new companies. The second argument is how many (default 4:
//! most tests make one to three companies, and each spare adds to every copy).

use restless_orgintel::{OrgIntel, TEST_SCHEMA_TEMPLATE_ENV};

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let url = args
        .next()
        .expect("usage: test_template <database url> [count]");
    let count: usize = args
        .next()
        .map_or(4, |n| n.parse().expect("count is a number"));
    let prefix = std::env::var(TEST_SCHEMA_TEMPLATE_ENV)
        .unwrap_or_else(|_| panic!("set {TEST_SCHEMA_TEMPLATE_ENV} to the template schema prefix"));
    for index in 0..count {
        let org = OrgIntel::ensure(&url, &format!("{prefix}_{index}"))
            .await
            .expect("migrate a test template schema");
        // Copying a database fails while anyone is connected to it.
        org.close().await;
    }
}
