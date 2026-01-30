mod actions;
mod state;
mod widgets;
mod window;

use gtk4::prelude::*;
use libadwaita as adw;

const APP_ID: &str = "io.github.gtk-emoji-menu";

fn main() -> gtk4::glib::ExitCode {
    adw::init().expect("Failed to initialize libadwaita");

    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk4::gio::ApplicationFlags::empty())
        .build();

    app.connect_startup(|_| load_css());
    app.connect_activate(build_ui);

    app.run()
}

fn load_css() {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(include_str!("../data/style.css"));
    gtk4::style_context_add_provider_for_display(
        &gtk4::gdk::Display::default().expect("Could not get default display"),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn build_ui(app: &adw::Application) {
    // If window exists, just present it (single instance)
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }

    let window = window::build_window(app);
    window.present();
}
