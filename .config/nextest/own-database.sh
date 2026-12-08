#!/bin/sh
# nextest run wrapper for the `qualify` profile: each test process gets a new database of its own
# on the server RESTLESS_TEST_ADMIN_URL names, dropped when it exits. SQLx serialises migrations
# with one lock per database, so a shared database ran every test's company-schema migrations one
# at a time (most of a 10-minute run). A database each also keeps tests from racing on schemas
# they share, such as restless_authority.
#
# With RESTLESS_TEST_TEMPLATE_DATABASE set, the database is a copy of that one, which holds a few
# spare company schemas already migrated (examples/test_template.rs in restless-orgintel). The
# test's first companies take them over (RESTLESS_TEST_SCHEMA_TEMPLATE, OrgIntel::ensure) instead
# of running all the migrations again, which was most of every test's time.
set -u
admin="${RESTLESS_TEST_ADMIN_URL:?set RESTLESS_TEST_ADMIN_URL to a database on a disposable server}"
database="t$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')_test"
template="${RESTLESS_TEST_TEMPLATE_DATABASE:-}"
psql "$admin" -qAtc "CREATE DATABASE $database${template:+ TEMPLATE $template}" >/dev/null || exit 1
# Disposable: the whole database goes below, so dropping a company schema is skipped (drop_schema).
RESTLESS_TEST_DATABASE_DISPOSABLE=1 RESTLESS_TEST_DATABASE_URL="${admin%/*}/$database" "$@"
status=$?
psql "$admin" -qAtc "DROP DATABASE $database WITH (FORCE)" >/dev/null 2>&1
exit "$status"
