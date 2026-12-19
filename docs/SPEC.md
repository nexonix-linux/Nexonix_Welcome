# Nexonix Welcome

## Goal
A small first-run app for Nexonix Linux. It greets the user on the first login, lets them pick dark or light theme, shows which Nexonix version and kernel they run, and can be told not to appear again. Finished for this round = the app is a `.deb` that is installed in the ISO, starts once after first login and can be opened later from the app menu.

## Features
- Window (about 520x640, libadwaita) with the Nexonix logo, a title "Welcome to Nexonix Linux" and a short paragraph.
- Appearance group: a switch "Dark theme" that reads and writes the GNOME setting `org.gnome.desktop.interface color-scheme` (`prefer-dark` or `default`). Hidden when the schema is not installed.
- System group: two read-only rows, "Nexonix Linux" with the version from `/etc/os-release` (`PRETTY_NAME` and `VERSION_ID`), and "Kernel" from `/proc/sys/kernel/osrelease`. No hardware information.
- A "Show this window at login" switch and a "Get started" button that closes the window. Turning the switch off stores the choice.
- Autostart: `/etc/xdg/autostart/nexonix-welcome.desktop` starts `nexonix-welcome --autostart`. With `--autostart` the app exits at once when the user has turned the window off. Without it the window always opens (app menu entry "Nexonix Welcome").
- First-run state is the marker file `$XDG_CONFIG_HOME/nexonix/welcome-disabled`. Present means "do not show at login".
- Debian package `nexonix-welcome` with the desktop entry, autostart entry and binary; it uses the icon `nexonix-logo` from `nexonix-branding`.

## Out of scope
- Installing drivers (NVIDIA), links, tutorials, tips, a software store, language selection, account setup.
- Hardware information, network access, telemetry.
- Windows and macOS builds.
- Translations (strings stay English but are not hard-coded in a way that blocks adding them later).

## Technical decisions
- Rust, `gtk4` and `libadwaita` crates (versions that match Debian 13: GTK 4.18, libadwaita 1.7), no other UI dependencies. Layout built in code, no `.ui` files and no Blueprint.
- Application id `com.nexonix.Welcome` (provisional, domain not owned). Binary `nexonix-welcome`.
- The system colour scheme is changed through `gio::Settings`; the app itself follows the system through libadwaita.
- The logic that does not need GTK (os-release parsing, marker file) lives in `system.rs` and `state.rs` and has unit tests.

## Current state
Empty folder with these documents.
