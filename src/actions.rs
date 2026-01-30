use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use std::process::Command;

/// Copy emoji to clipboard using wl-copy (more reliable than GDK clipboard for our use case)
fn copy_emoji(emoji: &str) {
    let _ = Command::new("wl-copy")
        .arg(emoji)
        .spawn()
        .and_then(|mut child| child.wait());
}

/// Paste using wtype to send Ctrl+V
fn paste_emoji() {
    let _ = Command::new("wtype")
        .args(["-M", "ctrl", "v", "-m", "ctrl"])
        .spawn();
}

/// Type emoji into the previously focused window, then close
/// Uses clipboard + Ctrl+V which is more reliable on GNOME
pub fn type_emoji(emoji: &str, window: &adw::ApplicationWindow) {
    // Copy to clipboard first (while window still open)
    copy_emoji(emoji);

    // Close window
    window.close();

    // Delay to allow focus to return, then paste
    glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
        paste_emoji();
    });
}

/// Type emoji but keep window open (for Shift+click multi-select)
pub fn type_emoji_keep_open(emoji: &str, window: &adw::ApplicationWindow) {
    copy_emoji(emoji);

    let window = window.clone();

    // Hide window to let focus return
    window.set_visible(false);

    // Paste, then show window again
    glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
        paste_emoji();

        glib::timeout_add_local_once(std::time::Duration::from_millis(150), move || {
            window.set_visible(true);
            window.present();
        });
    });
}

/// Copy emoji to clipboard (for right-click)
pub fn copy_to_clipboard(emoji: &str, _window: &adw::ApplicationWindow) {
    copy_emoji(emoji);
}
