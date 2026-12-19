# TODO

## feat: welcome window

- [x] chore: scaffold the GTK4 and libadwaita project
  - Do: `Cargo.toml` (package `nexonix-welcome`, `gtk4` and `libadwaita` crates for GTK 4.18 and libadwaita 1.7), `src/main.rs` creating an `adw::Application` with id `com.nexonix.Welcome` and an empty `adw::ApplicationWindow` titled "Nexonix Welcome" (520x640).
  - Done when: the window opens in WSLg and closes cleanly.
  - Check: `cargo check`

- [x] feat: show the greeting and system information
  - Do: `src/system.rs` with `os_release()` (parse `PRETTY_NAME` and `VERSION_ID` from `/etc/os-release`, unquote values) and `kernel()` (read `/proc/sys/kernel/osrelease`). Window content: `adw::StatusPage` with icon `nexonix-logo`, title and short paragraph, then a "System" `adw::PreferencesGroup` with two rows. Unit tests for the parser.
  - Done when: the window shows the Nexonix name, version and kernel; values fall back to "Unknown" when a file is missing.
  - Check: `cargo test`

- [ ] feat: add the appearance switch
  - Do: an "Appearance" group with an `adw::SwitchRow` "Dark theme" bound to `color-scheme` through `gio::Settings`; look the schema up with `gio::SettingsSchemaSource` first and skip the group when `org.gnome.desktop.interface` is missing.
  - Done when: toggling the switch changes the system colour scheme and the window follows it; the app does not crash without the schema.
  - Check: `cargo check`

- [ ] feat: add the first-run behaviour
  - Do: `src/state.rs` with the disabled marker (`is_disabled()`, `set_disabled(bool)`, directory from `glib::user_config_dir()` or `XDG_CONFIG_HOME`), an `adw::SwitchRow` "Show this window at login" and a "Get started" button that closes the window, and the `--autostart` argument handling (exit at once when disabled). Unit tests for the marker with a temporary directory.
  - Done when: with the switch off, `--autostart` exits without a window; without `--autostart` the window always opens.
  - Check: `cargo test`

## chore: packaging

- [ ] chore: package nexonix-welcome and add it to the ISO build
  - Do: `data/com.nexonix.Welcome.desktop` (Icon `nexonix-logo`), `data/nexonix-welcome-autostart.desktop` installed to `/etc/xdg/autostart/` with `Exec=nexonix-welcome --autostart`, `debian/` (debhelper, `cargo build --release`, Depends on `nexonix-branding`), extend `../Nexonix_Linux/packages/build.sh` to build sibling `Nexonix_*` folders that have a `debian/` directory, and add `nexonix-welcome` to the ISO package list. Document the quick way of installing the `.deb` into a running VM in `../Nexonix_Linux/build/README.md`.
  - Done when: `packages/build.sh` produces `nexonix-welcome_*.deb` and the `.deb` installs in the VM and opens from the app menu.
  - Check: `dpkg-deb --info` on the built package.
