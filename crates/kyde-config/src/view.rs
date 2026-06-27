//! Small persisted view preferences (e.g. flat-vs-tree changed-files list).
//! Persisted as JSON next to the other config (`~/.config/kyde/view.json`).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// User-facing view toggles that should survive restarts. Kept deliberately tiny and
/// independent of the theme/keymap/plugins stores. New booleans/enums can be added here
/// with `#[serde(default)]` so older `view.json` files keep loading.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct ViewPrefs {
    /// Show the Commit tab's changed files as a flat list (full relative paths) instead of
    /// the default directory tree — IntelliJ/JetBrains "flat list" style.
    #[serde(default)]
    pub commit_flat: bool,
}

impl ViewPrefs {
    fn config_path() -> PathBuf {
        let base = std::env::var("XDG_CONFIG_HOME").map_or_else(
            |_| {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
                PathBuf::from(home).join(".config")
            },
            PathBuf::from,
        );
        base.join("kyde").join("view.json")
    }

    /// Load view preferences from `view.json` (missing/invalid → defaults).
    pub fn load() -> Self {
        std::fs::read_to_string(Self::config_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Persist view preferences to `view.json` (best-effort).
    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_tree() {
        assert!(!ViewPrefs::default().commit_flat);
    }

    #[test]
    fn round_trips_through_json() {
        let prefs = ViewPrefs { commit_flat: true };
        let json = serde_json::to_string(&prefs).unwrap();
        let back: ViewPrefs = serde_json::from_str(&json).unwrap();
        assert!(back.commit_flat);
    }

    #[test]
    fn missing_field_falls_back_to_default() {
        // Older view.json files (or hand-edited ones) may omit the key entirely.
        let back: ViewPrefs = serde_json::from_str("{}").unwrap();
        assert!(!back.commit_flat);
    }
}
