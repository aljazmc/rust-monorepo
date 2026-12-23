#!/bin/bash

## Lints the repository, as the CI does: the shell scripts with ShellCheck, the
## format of every app, xtask and the universal tests with rustfmt, by
## rustfmt.toml, and the code of the workspace, tests included, with clippy,
## every warning an error.
##
##   ./lint.sh

set -euo pipefail

cd "$(dirname "$0")"

shellcheck lint.sh project.sh test.sh .github/packages.sh
cargo fmt --all --check
rustfmt --check tests/*.rs
cargo clippy --quiet --workspace --all-targets -- -D warnings
