//! The tests of starter, run on every target: gnu and musl.

use std::process::Command;

use starter::{greet, target};

#[test]
fn name() {
    assert_eq!(greet("Ada"), "Hello, Ada!");
    assert_eq!(greet("  Ada "), "Hello, Ada!");
}

#[test]
fn nobody() {
    assert_eq!(greet(""), "Hello, world!");
    assert_eq!(greet(" "), "Hello, world!");
}

#[test]
fn the_target() {
    let expected = if cfg!(target_env = "musl") { "musl" } else { "gnu" };
    assert_eq!(target(), expected);
}

/// The executable of the target, as it is run.
fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_starter")).args(args).output().expect("starter runs");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("UTF-8")
}

#[test]
fn main() {
    assert_eq!(run(&["Ada", "Lovelace"]), format!("Hello, Ada Lovelace! ({})\n", target()));
    assert_eq!(run(&["--version"]), format!("starter {}\n", env!("CARGO_PKG_VERSION")));
}
