//! Regressionstest fuer das Zusammenspiel von `tower-sessions` und `axum-oidc`.
//!
//! `axum-oidc` sucht die Session ueber den Typ `tower_sessions::Session` in den
//! Request-Extensions. Zieht `rest` eine andere `tower-sessions`-Version als
//! `axum-oidc`, sind das zwei verschiedene Typen: der Build laeuft durch, aber
//! jede authentifizierte Anfrage endet mit `SessionNotFound` (HTTP 500). Der
//! Fehler tritt nur mit dem Feature `oidc` auf und faellt mit `mock_auth` nicht
//! auf (so passiert in 2.7.1).

use std::collections::BTreeSet;

fn locked_versions(lock: &str, crate_name: &str) -> BTreeSet<String> {
    let name_line = format!("name = \"{crate_name}\"");
    let mut versions = BTreeSet::new();
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line.trim() == name_line {
            if let Some(version) = lines
                .next()
                .and_then(|l| l.trim().strip_prefix("version = \""))
                .and_then(|l| l.strip_suffix('"'))
            {
                versions.insert(version.to_string());
            }
        }
    }
    versions
}

#[test]
fn tower_sessions_is_locked_in_exactly_one_version() {
    let lock_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Cargo.lock");
    let lock = std::fs::read_to_string(lock_path).expect("Cargo.lock lesbar");

    for crate_name in ["tower-sessions", "tower-sessions-core"] {
        let versions = locked_versions(&lock, crate_name);
        assert_eq!(
            versions.len(),
            1,
            "{crate_name} ist in mehreren Versionen gelockt ({versions:?}); \
             rest und axum-oidc muessen dieselbe Version verwenden, sonst \
             findet axum-oidc die Session nicht (SessionNotFound / HTTP 500)"
        );
    }
}

#[test]
fn locked_versions_finds_every_version_of_a_crate() {
    let lock = "[[package]]\nname = \"foo\"\nversion = \"0.14.0\"\n\n\
                [[package]]\nname = \"foo\"\nversion = \"0.15.0\"\n\n\
                [[package]]\nname = \"foo-core\"\nversion = \"1.0.0\"\n";
    let versions = locked_versions(lock, "foo");
    assert_eq!(
        versions.into_iter().collect::<Vec<_>>(),
        vec!["0.14.0".to_string(), "0.15.0".to_string()]
    );
}
