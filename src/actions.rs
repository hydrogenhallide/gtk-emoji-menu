use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use std::process::Command;
use std::sync::OnceLock;

/// On GNOME/Mutter, wl-copy creates a hidden Wayland toplevel to satisfy the
/// compositor's focus requirement for clipboard ownership. That surface shows
/// up as a "wl-copy" dock entry and steals keyboard focus, so the emoji
/// window can't close cleanly. Detect GNOME and use the GDK clipboard
/// (served by our own already-focused window) in that case.
fn on_gnome() -> bool {
    static IS_GNOME: OnceLock<bool> = OnceLock::new();
    *IS_GNOME.get_or_init(|| {
        std::env::var("XDG_CURRENT_DESKTOP")
            .ok()
            .map(|v| v.split(':').any(|p| p.eq_ignore_ascii_case("GNOME")))
            .unwrap_or(false)
    })
}

/// Copy emoji to clipboard.
/// - GNOME: GDK clipboard (no extra wl-copy surface).
/// - Elsewhere: wl-copy (persists past app exit on wlroots etc.).
fn copy_emoji(emoji: &str, window: &adw::ApplicationWindow) {
    if on_gnome() {
        window.clipboard().set_text(emoji);
    } else {
        let _ = Command::new("wl-copy")
            .arg(emoji)
            .spawn()
            .and_then(|mut child| child.wait());
    }
}

/// Paste using wtype to send Ctrl+V
fn paste_emoji() {
    let _ = Command::new("wtype")
        .args(["-M", "ctrl", "v", "-m", "ctrl"])
        .spawn();
}

/// Type emoji into the previously focused window, then close.
/// On GNOME the GDK clipboard is owned by our window, so we must hide
/// (not close) until paste finishes; otherwise the clipboard data dies first.
pub fn type_emoji(emoji: &str, window: &adw::ApplicationWindow) {
    copy_emoji(emoji, window);

    if on_gnome() {
        let window = window.clone();
        window.set_visible(false);
        glib::timeout_add_local_once(std::time::Duration::from_millis(150), move || {
            paste_emoji();
            glib::timeout_add_local_once(std::time::Duration::from_millis(150), move || {
                window.close();
            });
        });
    } else {
        window.close();
        glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
            paste_emoji();
        });
    }
}

/// Type emoji but keep window open (for Shift+click multi-select)
pub fn type_emoji_keep_open(emoji: &str, window: &adw::ApplicationWindow) {
    copy_emoji(emoji, window);

    let window = window.clone();

    window.set_visible(false);

    glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
        paste_emoji();

        glib::timeout_add_local_once(std::time::Duration::from_millis(150), move || {
            window.set_visible(true);
            window.present();
        });
    });
}

/// Copy emoji to clipboard (for right-click)
pub fn copy_to_clipboard(emoji: &str, window: &adw::ApplicationWindow) {
    copy_emoji(emoji, window);
}
