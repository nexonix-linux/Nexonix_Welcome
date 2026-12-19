# Nexonix Welcome

First-run welcome app for Nexonix Linux: GTK4 + libadwaita in Rust. Details: docs/SPEC.md, plan: docs/TODO.md, discoveries: docs/PROGRESS.md, terms: docs/GLOSSARY.md. Project-wide context: ../PRODUCT.md and ../ROADMAP.md, stack decision in ../docs/adr/0001-app-stack.md.

## Commands
- Build and run happen in Debian under WSL2 (needs `cargo`, `libgtk-4-dev`, `libadwaita-1-dev`); keep the working tree on the Linux filesystem or build with `CARGO_TARGET_DIR=/root/nexonix-welcome-target`.
- Check: `cargo check`, tests: `cargo test`, run: `cargo run` (WSLg shows the window).
- Package: `dpkg-buildpackage -b -us -uc`; the `.deb` goes into `../Nexonix_Linux/build/config/packages.chroot/` through `../Nexonix_Linux/packages/build.sh`.

## Layout
- `src/` Rust code: `main.rs` (application, window), `system.rs` (os-release and kernel reading), `state.rs` (first-run marker)
- `data/` desktop entry and autostart entry
- `debian/` Debian packaging

## Conventions
- `main` is merged only by the user, or when the user asks. Work happens on `type/description` branches cut from `dev` and merged back into `dev`.
- The only developer machine is Windows. GUI runs in WSLg, which is not a GNOME session: tray, portals and the system colour scheme behave differently there. Record anything not verified in a real Nexonix session in PROGRESS.md.
- No network access, no telemetry, nothing is written outside the user's config directory.
- Code, comments and UI strings in English. Default: no comments.
