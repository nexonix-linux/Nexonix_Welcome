mod system;

use adw::prelude::*;
use gtk::gio;

const APP_ID: &str = "com.nexonix.Welcome";

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_window);
    app.run()
}

fn build_window(app: &adw::Application) {
    let page = adw::PreferencesPage::new();
    page.add(&greeting_group());
    if let Some(group) = appearance_group() {
        page.add(&group);
    }
    page.add(&system_group());

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&page));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Nexonix Welcome")
        .default_width(520)
        .default_height(640)
        .content(&toolbar)
        .build();
    window.present();
}

fn greeting_group() -> adw::PreferencesGroup {
    let status = adw::StatusPage::builder()
        .icon_name("nexonix-logo")
        .title("Welcome to Nexonix Linux")
        .description("A calm graphite desktop built on Debian and GNOME. Make yourself at home.")
        .build();
    let group = adw::PreferencesGroup::new();
    group.add(&status);
    group
}

fn appearance_group() -> Option<adw::PreferencesGroup> {
    const SCHEMA: &str = "org.gnome.desktop.interface";
    const KEY: &str = "color-scheme";
    gio::SettingsSchemaSource::default()?.lookup(SCHEMA, true)?;

    let settings = gio::Settings::new(SCHEMA);
    let row = adw::SwitchRow::builder().title("Dark theme").build();
    row.set_active(settings.string(KEY) == "prefer-dark");

    let writer = settings.clone();
    row.connect_active_notify(move |row| {
        let value = if row.is_active() { "prefer-dark" } else { "default" };
        let _ = writer.set_string(KEY, value);
    });
    let row_follow = row.clone();
    settings.connect_changed(Some(KEY), move |settings, key| {
        row_follow.set_active(settings.string(key) == "prefer-dark");
    });

    let group = adw::PreferencesGroup::builder().title("Appearance").build();
    group.add(&row);
    Some(group)
}

fn system_group() -> adw::PreferencesGroup {
    let os = system::os_release();
    let group = adw::PreferencesGroup::builder().title("System").build();
    group.add(&info_row(&os.name, &os.version));
    group.add(&info_row("Kernel", &system::kernel()));
    group
}

fn info_row(title: &str, value: &str) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(title).build();
    let label = gtk::Label::builder().label(value).css_classes(["dim-label"]).build();
    row.add_suffix(&label);
    row
}
