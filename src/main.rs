mod state;
mod system;

use adw::prelude::*;
use gtk::gio;

const APP_ID: &str = "com.nexonix.Welcome";

fn main() -> gtk::glib::ExitCode {
    let autostart = std::env::args().any(|arg| arg == "--autostart");
    if autostart && state::is_disabled() {
        return gtk::glib::ExitCode::SUCCESS;
    }
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_window);
    app.run_with_args(&["nexonix-welcome"])
}

fn build_window(app: &adw::Application) {
    let settings = gtk::Box::new(gtk::Orientation::Vertical, 18);
    settings.set_hexpand(true);
    settings.set_valign(gtk::Align::Center);
    if let Some(group) = appearance_group() {
        settings.append(&group);
    }
    settings.append(&system_group());
    settings.append(&startup_group());

    let content = gtk::Box::new(gtk::Orientation::Horizontal, 36);
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(32);
    content.set_margin_end(32);
    content.append(&greeting());
    content.append(&settings);

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .child(&content)
        .build();

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&scroller));

    adw::ApplicationWindow::builder()
        .application(app)
        .title("Nexonix Welcome")
        .default_width(800)
        .content(&toolbar)
        .build()
        .present();
}

fn greeting() -> gtk::Box {
    let column = gtk::Box::new(gtk::Orientation::Vertical, 12);
    column.set_width_request(280);
    column.set_valign(gtk::Align::Center);

    let logo = gtk::Image::builder().icon_name("nexonix-logo").pixel_size(96).build();
    let title = gtk::Label::builder()
        .label("Welcome to Nexonix Linux")
        .wrap(true)
        .justify(gtk::Justification::Center)
        .css_classes(["title-2"])
        .build();
    let text = gtk::Label::builder()
        .label("A calm graphite desktop built on Debian and GNOME. Make yourself at home.")
        .wrap(true)
        .justify(gtk::Justification::Center)
        .css_classes(["dim-label"])
        .build();
    column.append(&logo);
    column.append(&title);
    column.append(&text);
    column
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

fn startup_group() -> adw::PreferencesGroup {
    let row = adw::SwitchRow::builder().title("Show this window at login").build();
    row.set_active(!state::is_disabled());
    row.connect_active_notify(|row| {
        let _ = state::set_disabled(!row.is_active());
    });
    let group = adw::PreferencesGroup::new();
    group.add(&row);
    group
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
