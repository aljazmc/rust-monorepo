#!/bin/bash

## Rust of rust-monorepo, in Docker (the official image of Rust, with what the
## Dockerfile adds, as in the CI):
##
##   ./project.sh test <app>         build it for Linux with glibc and static with musl, and test
##                                   it on each
##   ./project.sh build <app> [target...]
##                                   build it, for gnu and musl or the targets given, and pack each
##                                   into build/<app>-<version>-<triple>.tar.gz
##   ./project.sh run <app> <target> [args...]
##                                   run its build for a target, e.g. ./project.sh run starter musl Ada
##   ./project.sh check [app]        test every app, or one, as the release workflow does
##   ./project.sh lint               check the shell scripts with ShellCheck and the Rust with rustfmt
##                                   and clippy, as the CI does (lint.sh)
##   ./project.sh cargo <args>       run Cargo, e.g. ./project.sh cargo tree
##   ./project.sh clean [-n]         remove build/ and target/, and the image of the Dockerfile
##   ./project.sh shell              a shell in the container of Rust

set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

export HOST_UID HOST_GID
HOST_UID=$(id -u)
HOST_GID=$(id -g)

## run <command...>: in the container of Rust, built from the Dockerfile the first time
run() {
    docker compose --progress quiet run --build --rm rust "$@"
}

## need <command> <app>: stops with the usage when no app is given
need() {
    [ -n "${2:-}" ] || { echo "usage: ./project.sh $1 <app>" >&2; exit 1; }
}

## test_app <app>: test.sh in the container of Rust
test_app() {
    run ./test.sh "$1"
}

## run_app <app> <target> [args...]: the build of an app for a target
run_app() {
    local app=${1:-} target=${2:-}
    if [ -z "$app" ] || [ -z "$target" ]; then
        echo "usage: ./project.sh run <app> <gnu|musl> [args...]" >&2
        exit 1
    fi
    shift 2
    case "$target" in
        gnu | musl)
            [ -x "build/$app/$target/$app" ] ||
                { echo "no $target build of $app: run ./project.sh build $app first" >&2; exit 1; }
            run "build/$app/$target/$app" "$@"
            ;;
        *) echo "unknown target $target: one of gnu, musl" >&2; exit 1 ;;
    esac
}

## check [app]: tests every app of .github/packages.sh, or the one given, on
## every target, as the release workflow does
check() {
    local packages=() package
    if [ -n "${1:-}" ]; then
        .github/packages.sh path "$1" > /dev/null
        packages=("$1")
    else
        mapfile -t packages < <(.github/packages.sh list)
    fi
    for package in "${packages[@]}"; do
        test_app "$package"
        echo "$package: ok"
    done
}

clean() {

    ## Removes build/ and the builds of Cargo in target/, after stopping the
    ## containers and removing the image of the Dockerfile: ./project.sh clean
    ## [-n], -n listing them only;
    ## without -n it prints nothing unless something fails. It works in the
    ## repository of this script whichever directory it runs from, and removes
    ## only files git ignores and does not track, so never a committed file, a
    ## secret or the files of an editor.
    local dry=""
    case "${1:-}" in
        "") ;;
        -n | --dry-run) dry=1 ;;
        *)
            echo "usage: ./project.sh clean [-n]" >&2
            exit 1
            ;;
    esac

    local root
    # the folder of this script, which it changed to at the start
    root=$PWD
    cd "$root" || exit 1
    if [[ "$(git rev-parse --show-toplevel 2> /dev/null)" != "$root" ]]; then
        echo "clean: $root is not the root of a git repository, nothing removed" >&2
        exit 1
    fi

    # whole folders, each only if git ignores it and tracks nothing in it
    local folders=(build target) folder
    local file

    local remove=()
    for folder in "${folders[@]}"; do
        [[ -e "$folder" ]] || continue
        if ! git check-ignore -q "$folder/"; then
            echo "clean: keeping $folder, git does not ignore it" >&2
        elif [[ -n "$(git ls-files -- "$folder")" ]]; then
            echo "clean: keeping $folder, git tracks files in it" >&2
        else
            remove+=("$folder")
        fi
    done

    if [[ -n "$dry" ]]; then
        if docker info > /dev/null 2>&1; then
            echo "would stop and remove the containers, the network and the image"
        fi
        for file in "${remove[@]}"; do
            echo "would remove $file"
        done
        return 0
    fi

    if docker info > /dev/null 2>&1; then
        docker compose --progress quiet down --volumes --remove-orphans --rmi local
    fi
    for file in "${remove[@]}"; do
        rm -rf -- "$file"
    done

}


case "${1:-}" in
    test) need test "${2:-}"; test_app "$2" ;;
    build) need build "${2:-}"; shift; run cargo xtask build "$@" ;;
    run) shift; run_app "$@" ;;
    check) check "${2:-}" ;;
    lint) run ./lint.sh ;;
    cargo) shift; run cargo "$@" ;;
    shell) run bash ;;
    clean) shift; clean "$@" ;;
    *)
        sed -n '3,/^$/s/^## \{0,1\}//p' "$0"
        exit 1
        ;;
esac
