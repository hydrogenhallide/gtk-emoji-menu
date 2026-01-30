use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    recent: Vec<String>,
    favorites: Vec<String>,
}

impl AppState {
    pub fn new() -> Self {
        load_state().unwrap_or_default()
    }

    pub fn add_recent(&mut self, emoji: &str) {
        // Remove if already exists
        self.recent.retain(|e| e != emoji);
        // Add to front
        self.recent.insert(0, emoji.to_string());
        // Keep max 30 recent
        self.recent.truncate(30);
        // Persist
        save_state(self);
    }

    pub fn recent_emojis(&self) -> &[String] {
        &self.recent
    }

    pub fn favorites(&self) -> &[String] {
        &self.favorites
    }

    pub fn toggle_favorite(&mut self, emoji: &str) {
        if let Some(pos) = self.favorites.iter().position(|e| e == emoji) {
            self.favorites.remove(pos);
        } else {
            self.favorites.push(emoji.to_string());
        }
        save_state(self);
    }

    pub fn is_favorite(&self, emoji: &str) -> bool {
        self.favorites.contains(&emoji.to_string())
    }
}

fn config_path() -> Option<PathBuf> {
    ProjectDirs::from("io", "github", "gtk-emoji-menu")
        .map(|dirs| dirs.config_dir().join("state.json"))
}

fn load_state() -> Option<AppState> {
    let path = config_path()?;
    let contents = fs::read_to_string(&path).ok()?;
    serde_json::from_str(&contents).ok()
}

fn save_state(state: &AppState) {
    if let Some(path) = config_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(state) {
            let _ = fs::write(&path, json);
        }
    }
}
