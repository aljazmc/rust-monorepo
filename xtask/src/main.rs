//! Builds an app for its two targets, from `<app>/Cargo.toml`, into
//! `build/<app>/<target>/`, and packs each into the file of its release:
//!
//! ```text
//! build/<app>-<version>-x86_64-unknown-linux-gnu.tar.gz     <app>, for Linux with glibc
//! build/<app>-<version>-x86_64-unknown-linux-musl.tar.gz    <app>, static, for any Linux
//!
//! cargo xtask build <app> [gnu|musl ...]
//! ```
//!
//! Without targets it builds both. The version is that of `<app>/Cargo.toml`.

use std::fs;
use std::path::Path;
use std::process::{Command, exit};

/// The targets, by their short name and the triple of Rust.
const TARGETS: [(&str, &str); 2] = [("gnu", "x86_64-unknown-linux-gnu"), ("musl", "x86_64-unknown-linux-musl")];

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    exit(1);
}

/// The version of the manifest of an app: its first `version = "..."`.
fn version(app: &str) -> String {
    let manifest = fs::read_to_string(format!("{app}/Cargo.toml"))
        .unwrap_or_else(|_| fail(&format!("app not found: no {app}/Cargo.toml")));
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .unwrap_or_else(|| fail(&format!("{app}/Cargo.toml: no version = \"<major.minor.patch>\"")));
    let numbers: Vec<&str> = version.split('-').next().unwrap_or("").split('.').collect();
    if numbers.len() != 3 || numbers.iter().any(|n| n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit())) {
        fail(&format!("{app}/Cargo.toml: version {version} is not a semantic version"));
    }
    version.to_string()
}

fn run(command: &mut Command, what: &str) {
    match command.status() {
        Ok(status) if status.success() => {}
        _ => fail(what),
    }
}

fn build(app: &str, targets: &[String]) {
    let version = version(app);
    for name in targets {
        let triple = TARGETS
            .iter()
            .find(|(short, _)| short == name)
            .map(|(_, triple)| *triple)
            .unwrap_or_else(|| fail(&format!("unknown target {name}: one of gnu, musl")));
        run(
            Command::new("cargo").args(["build", "--quiet", "--release", "--package", app, "--target", triple]),
            &format!("{app}: the {name} build failed"),
        );
        let out = format!("build/{app}/{name}");
        fs::create_dir_all(&out).unwrap_or_else(|e| fail(&format!("{out}: {e}")));
        fs::copy(format!("target/{triple}/release/{app}"), format!("{out}/{app}"))
            .unwrap_or_else(|e| fail(&format!("{out}/{app}: {e}")));
        // a tar.gz, which keeps the mode of the executable, and the same for the same build
        let release = format!("build/{app}-{version}-{triple}.tar.gz");
        run(
            Command::new("tar").args([
                "--sort=name",
                "--mtime=@315532800",
                "--owner=0",
                "--group=0",
                "--numeric-owner",
                "-czf",
                &release,
                "-C",
                &out,
                app,
            ]),
            &format!("{release}: tar failed"),
        );
        println!("created: {release}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command, app, targets @ ..] if command == "build" && Path::new(app).is_dir() => {
            let all: Vec<String> = TARGETS.iter().map(|(short, _)| short.to_string()).collect();
            build(app, if targets.is_empty() { &all } else { targets });
        }
        [command, app, ..] if command == "build" => fail(&format!("app not found: {app}")),
        _ => fail("usage: cargo xtask build <app> [gnu|musl ...]"),
    }
}
