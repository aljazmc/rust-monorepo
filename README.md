# rust-monorepo

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust: 1.100](https://img.shields.io/badge/Rust-1.100-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Targets: glibc, musl](https://img.shields.io/badge/targets-glibc%20%C2%B7%20musl-0a7bbb)](#targets)
[![Lint: clippy, rustfmt, ShellCheck](https://img.shields.io/badge/lint-clippy%20%C2%B7%20rustfmt%20%C2%B7%20ShellCheck-dea584)](#usage)
[![Docker: rust](https://img.shields.io/badge/Docker-rust-2496ed?logo=docker&logoColor=white)](https://hub.docker.com/_/rust)
[![CI: local, act](https://img.shields.io/badge/CI-local%2C%20act-6b4fbb?logo=githubactions&logoColor=white)](#continuous-integration)

A monorepo of Rust command-line apps: each app is written once and built for two Linux targets, with glibc and static with musl. Each app has its own folder in one Cargo workspace; a shared builder and test runner sit at the root.

## Repository layout

| Path | Purpose |
| --- | --- |
| `<app>/` | One app: `Cargo.toml`, with its version, a library, `src/lib.rs`, with its code, a main, `src/main.rs`, a `README.md`, and its own tests, `tests/*.rs`. For example `starter/`. |
| `tests/` | The universal tests, which every app passes: programs compiled with `rustc` and run with the app, `build/tests/<test> <app>`. It is not an app. |
| `Cargo.toml`, `Cargo.lock` | The workspace: every app, and `xtask`. |
| `xtask/`, `.cargo/config.toml` | The builder: builds an app for its targets into `build/<app>/<target>/` and packs each into the file of its release. Run it with `cargo xtask build <app> [gnu\|musl ...]`. It is not an app. |
| `test.sh` | Runs the universal tests of `tests/`, builds and packs an app with `cargo xtask`, checks that each build answers `--version`, and runs its tests with `cargo test` on every target. |
| `lint.sh`, `rustfmt.toml` | Lints the shell scripts with ShellCheck, and the Rust with rustfmt, by `rustfmt.toml`, and with [clippy](https://doc.rust-lang.org/clippy/), every warning an error. |
| `Dockerfile` | The official image of Rust, with clippy, rustfmt, the target of musl and ShellCheck, as the CI adds them. |
| `.github/act/ci.yml` | The local continuous integration workflow. |
| `.github/packages.sh` | The packages, their versions and release tags, shared by the local CI and the release workflow. |
| `.github/workflows/publish.yml` | The release workflow. Only its `lint` job (ShellCheck) is active until there is something to release. |

## Targets

Every app is built for the two ways a Linux executable is most often shipped: linked to the system's C library, and static, for any Linux.

| Target | Build | Release file | Runs on |
| --- | --- | --- | --- |
| `gnu` | `build/<app>/gnu/<app>`, for `x86_64-unknown-linux-gnu` | `<app>-<version>-x86_64-unknown-linux-gnu.tar.gz` | Linux with glibc |
| `musl` | `build/<app>/musl/<app>`, static, for `x86_64-unknown-linux-musl` | `<app>-<version>-x86_64-unknown-linux-musl.tar.gz` | any Linux on x86-64 |

The code is shared; what differs between targets is kept in one place of an app, `target()` in `starter/src/lib.rs` in the starter, behind `cfg!(target_env = "musl")`. Every app answers `--version` with `<app> <version>` on every target, which `test.sh` checks. The tar.gz keeps the mode of the executable and carries a fixed time.

## Apps

`starter/` is a command-line app that greets the name it is given, or the world, and names the target it was built for: `Hello, Ada! (musl)`. It also serves as the template for new apps:

1. Copy `starter/` to `<name>/`, and add it to `members` in `Cargo.toml`.
2. Replace `starter` with `<name>` in its `Cargo.toml`, `src/main.rs` and tests, and set its version.
3. Keep the answer to `--version`, and adapt its tests.

## Usage

Rust, Cargo, clippy, rustfmt and ShellCheck run in Docker, in the official image of [Rust](https://hub.docker.com/_/rust), with what the `Dockerfile` adds to it, as the CI does, so nothing needs to be installed on the host:

```sh
./project.sh test starter              # build it for every target and test it on each
./project.sh build starter [gnu ...]   # build and pack it into build/, for every target or those given
./project.sh run starter musl Ada      # run a build: gnu or musl
./project.sh check [name]              # test every app, or one, as the release workflow does
./project.sh lint                      # check the scripts with ShellCheck and the Rust with rustfmt and clippy
./project.sh cargo <args>              # run any Cargo command, e.g. ./project.sh cargo tree
./project.sh clean [-n]                # remove build/, target/ and the image (-n only lists them)
./project.sh shell                     # open a shell in the container of Rust
```

`docker-compose.yml` builds the image of the `Dockerfile` the first time, and runs every command as the host user on the repository, so the files it writes belong to that user. The official image is pinned by tag and digest. `build/` and `target/`, where Cargo builds, are ignored by git. To apply the fixes rustfmt and clippy can make, run `./project.sh cargo fmt --all` and `./project.sh cargo clippy --fix --allow-dirty`.

`clean` removes only files that git ignores and does not track, so it never touches a committed file or a secret. It works from any directory and prints nothing unless something fails.

## Continuous integration

The CI runs locally only, with [act](https://github.com/nektos/act), never on GitHub:

```sh
gh act --trust-project-actrc
```

act reads `.actrc`, which runs `.github/act/ci.yml` with the official image of Rust, and adds to it what the `Dockerfile` adds. Without `--trust-project-actrc`, act ignores the container options in `.actrc`, which mount the output volume. The workflow checks the scripts with ShellCheck and the Rust with rustfmt and clippy, builds, packs and tests every app, and copies the release files to the `rust-monorepo-ci` Docker volume.

## Naming conventions

An app's folder is named after the app, in kebab case, the name of its crate, its executable and its builds. The `version` of its `Cargo.toml` is a semantic version. A release is tagged `<name>-v<version>`, and its files are named `<name>-<version>-<triple>.tar.gz`: for example, `starter-v1.0.0`, with `starter-1.0.0-x86_64-unknown-linux-gnu.tar.gz` and `starter-1.0.0-x86_64-unknown-linux-musl.tar.gz`.

## Releases

Each app is a package of its own: it is tested, versioned and released independently, while the tooling at the root is shared. `.github/packages.sh` defines the packages, the folders with a `Cargo.toml` but `xtask`, for the local CI and the release workflow alike:

```sh
.github/packages.sh list                 # the packages
.github/packages.sh tag starter          # the release tag of one, starter-v1.0.0
.github/packages.sh unreleased           # the packages whose version has no release yet
```

`.github/workflows/publish.yml` releases on every push to `main`: each app whose version has no tag `<app>-v<version>` yet is built and tested on every target, and released on GitHub with that tag, its two files, and the commits since its previous release as notes. Raising an app's version is therefore what releases it; an app that changed without a new version only produces a warning. A failed job can be rerun, as it keeps the release of its first run. To run the same checks locally, before raising a version or at any other time, use `./project.sh check`, or `./project.sh check <app>` for one app.

The workflow stays commented out until there is something to release, except for its `lint` job, which runs ShellCheck on every push to `main`. To enable it, remove the `# ` at the start of the remaining lines. The workflow runs on GitHub's `ubuntu-latest`, with Rust 1.100.1 and the target of musl.

## License

Released under the [MIT License](LICENSE).
