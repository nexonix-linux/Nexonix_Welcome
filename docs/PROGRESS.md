# Progress notes

Facts for later sessions that the code does not show.

- Debian 13 toolchain in WSL2: rustc 1.85.1, GTK 4.18.6, libadwaita 1.7.6. Crate versions must support these.
- WSLg is not a GNOME session: the GNOME colour scheme setting may be missing there, so the appearance group is optional by design.
- Crates for rustc 1.85: `gtk4` 0.10 with `libadwaita` 0.8 (0.9 needs gtk4 0.11 and rustc 1.92). `Cargo.lock` was generated with `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update`; keep the lockfile, and use that variable if you must regenerate it.
