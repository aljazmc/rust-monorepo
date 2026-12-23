# starter

The template for new apps in [rust-monorepo](https://github.com/aljazmc/rust-monorepo): a command-line app that greets a given name, or the world when no name is given, built from the same Rust code for two targets.

| Target | Release file | Run it with |
| --- | --- | --- |
| Linux with glibc | `starter-<version>-x86_64-unknown-linux-gnu.tar.gz`: `starter` | `./starter Ada` |
| Linux, static, with musl | `starter-<version>-x86_64-unknown-linux-musl.tar.gz`: `starter` | `./starter Ada`, on any Linux |

```text
$ ./starter Ada
Hello, Ada! (musl)
$ ./starter --version
starter 1.0.0
```

`target()` in `src/lib.rs` holds what differs between the targets; the rest of the code is shared.
