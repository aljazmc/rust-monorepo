#!/bin/bash

## Tests an app: the universal tests of tests/, which every app passes, each a
## program compiled with rustc and run with the app; then it builds and packs
## the app for its two targets with cargo xtask, checks that each build answers
## --version with "<app> <version>", and runs its own tests, <app>/tests/ with
## cargo test, compiled for each target: Linux with glibc, and static with musl.
##
##   ./test.sh <app>

set -euo pipefail

cd "$(dirname "$0")"

app=${1:-}
[ -n "$app" ] || { echo "usage: ./test.sh <app>" >&2; exit 1; }
[ -f "$app/Cargo.toml" ] || { echo "app not found: $app" >&2; exit 1; }
[ -d "$app/tests" ] || { echo "no $app/tests/" >&2; exit 1; }

version=$(.github/packages.sh version "$app")
targets=(gnu:x86_64-unknown-linux-gnu musl:x86_64-unknown-linux-musl)

## expect <target> <command...>: the build answers --version with
## "<app> <version>", as every app does, on its target
expect() {
    local target=$1 output
    shift
    output=$("$@" --version)
    [ "$output" = "$app $version" ] ||
        { echo "$app on $target: --version said \"$output\", not \"$app $version\"" >&2; exit 1; }
    echo "  $target: $output"
}

mkdir -p build/tests
for test in tests/*.rs; do
    name=$(basename "$test" .rs)
    rustc --edition 2024 -D warnings -o "build/tests/$name" "$test"
    "build/tests/$name" "$app"
done

cargo xtask build "$app"

for target in "${targets[@]}"; do
    expect "${target%%:*}" "build/$app/${target%%:*}/$app"
    cargo test --quiet --package "$app" --target "${target#*:}" --test '*'
done
echo "$app: ok"
