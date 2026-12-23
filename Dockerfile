# The Rust of ./project.sh: the official image, with what the CI adds to it, in
# .github/act/ci.yml: clippy and rustfmt, the static target of musl, and
# ShellCheck.
FROM rust:1.100.1-slim-trixie@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819

RUN apt-get update \
    && apt-get install -y --no-install-recommends shellcheck \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add clippy rustfmt \
    && rustup target add x86_64-unknown-linux-musl
