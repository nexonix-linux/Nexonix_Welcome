# Nexonix Welcome

<p align="center">
  <img src="assets/icon/icon.svg" alt="Nexonix Welcome icon" width="128">
</p>

A small first-run welcome app for Nexonix Linux.

## Overview

Nexonix Welcome greets the user on the first login, shows which Nexonix version and kernel they run, and lets them switch between dark and light theme. It can be told not to appear again and stays available in the app menu.

It is the first GTK4 app of the Nexonix project, so it also serves as the test of the toolchain, packaging and shared design. It works offline, collects no telemetry and writes nothing outside the user's config directory.

## Features

- Greeting with the Nexonix logo on the left, settings on the right
- "Dark theme" switch that reads and writes the GNOME `color-scheme` setting (hidden when the schema is not installed)
- Read-only rows with the Nexonix Linux version from `/etc/os-release` and the kernel version
- "Show this window at login" switch; the choice is stored in `$XDG_CONFIG_HOME/nexonix/welcome-disabled`
- Autostart entry that starts `nexonix-welcome --autostart` and exits at once if the user turned the window off
- Debian package `nexonix-welcome`, built into the Nexonix Linux ISO

## Technologies Used

- [Rust](https://www.rust-lang.org/)
- [GTK 4](https://www.gtk.org/) through the [gtk4](https://crates.io/crates/gtk4) crate
- [libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/) through the [libadwaita](https://crates.io/crates/libadwaita) crate
- Debian packaging for distribution

## Getting Started

To get started with Nexonix Welcome, follow these steps:

1. Install Rust and the development libraries on Debian 13 (on Windows, use WSL2):

   `apt-get install -y cargo libgtk-4-dev libadwaita-1-dev`

2. Run the app:

   `cargo run`

3. Run the tests:

   `cargo test`

4. Build the `.deb` package:

   `dpkg-buildpackage -b -us -uc`

   The package is picked up for the ISO by `packages/build.sh` in [Nexonix_Linux](../Nexonix_Linux).

## Usage

Once the project is running, you can:

1. Switch between dark and light theme with the "Dark theme" switch.
2. Check the Nexonix Linux and kernel versions.
3. Turn off "Show this window at login" so the window no longer opens by itself. Reopen it any time from the app menu.

## License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
