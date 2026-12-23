//! A universal test, for every app: its Cargo.toml names it after its folder and
//! gives it a semantic version, the workspace has it as a member, and it has a
//! main, `src/main.rs`, a library, `src/lib.rs`, for its tests, a README.md and
//! its own tests, `tests/*.rs`.
//!
//! ```text
//! rustc --edition 2024 -o build/tests/app_manifest tests/app_manifest.rs && build/tests/app_manifest <app>
//! ```

use std::fs;
use std::path::Path;
use std::process::exit;

fn check(condition: bool, message: &str) {
    if !condition {
        eprintln!("app_manifest: {message}");
        exit(1);
    }
}

/// The value of the first `<key> = "..."` of a manifest.
fn value<'a>(manifest: &'a str, key: &str) -> Option<&'a str> {
    manifest.lines().find_map(|line| line.strip_prefix(&format!("{key} = \""))?.strip_suffix('"'))
}

fn main() {
    let app = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: app_manifest <app>");
        exit(1);
    });
    let manifest = fs::read_to_string(format!("{app}/Cargo.toml")).unwrap_or_default();
    check(value(&manifest, "name") == Some(&app), &format!("Cargo.toml does not name it {app}"));
    let version = value(&manifest, "version").unwrap_or("");
    let core: Vec<&str> = version.split('-').next().unwrap_or("").split('.').collect();
    check(
        core.len() == 3 && core.iter().all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())),
        "Cargo.toml has no semantic version",
    );
    let workspace = fs::read_to_string("Cargo.toml").unwrap_or_default();
    check(workspace.contains(&format!("\"{app}\"")), "the workspace of Cargo.toml has no member of it");
    for file in ["src/main.rs", "src/lib.rs", "README.md"] {
        check(Path::new(&app).join(file).is_file(), &format!("no {app}/{file}"));
    }
    let tests = fs::read_dir(format!("{app}/tests")).map(|entries| {
        entries.flatten().any(|entry| entry.path().extension().is_some_and(|extension| extension == "rs"))
    });
    check(tests.unwrap_or(false), &format!("no tests in {app}/tests/"));
    println!("  app_manifest: ok");
}
