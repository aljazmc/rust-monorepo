//! The starter app, and the template for new apps: the greeting, the same on
//! every target, and what differs between the targets.

/// Whom the greeting is for when nobody is named.
pub const WORLD: &str = "world";

/// The greeting for someone, or for the world when nobody is named.
pub fn greet(name: &str) -> String {
    let who = name.trim();
    format!("Hello, {}!", if who.is_empty() { WORLD } else { who })
}

/// The target, as `cargo xtask build` names it: gnu or musl.
pub fn target() -> &'static str {
    if cfg!(target_env = "musl") { "musl" } else { "gnu" }
}

/// The version of Cargo.toml.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
