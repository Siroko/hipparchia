use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Persistent user settings for the Hipparchia Editor.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorSettings {
    /// User-chosen "My sketches" folder, remembered across sessions.
    pub my_sketches_dir: Option<PathBuf>,
}

impl EditorSettings {
    /// Default cross-platform settings file path:
    /// `<config_dir>/hipparchia-editor/settings.json`.
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .or_else(dirs::data_local_dir)
            .unwrap_or_else(std::env::temp_dir)
            .join("hipparchia-editor")
            .join("settings.json")
    }

    /// Loads settings from the default path, returning defaults if missing or unreadable.
    pub fn load() -> Self {
        Self::load_from(&Self::default_path())
    }

    /// Loads settings from an explicit path, returning defaults if missing or invalid.
    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    /// Saves settings to the default path.
    pub fn save(&self) -> io::Result<()> {
        self.save_to(&Self::default_path())
    }

    /// Saves settings to an explicit path, creating parent directories as needed.
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        fs::write(path, json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_on_disk() {
        let temp = tempfile::tempdir().expect("tempdir");
        let file = temp.path().join("nested").join("settings.json");

        assert_eq!(EditorSettings::load_from(&file), EditorSettings::default());

        let original = EditorSettings {
            my_sketches_dir: Some(temp.path().join("my-sketches")),
        };
        original.save_to(&file).expect("save settings");

        let loaded = EditorSettings::load_from(&file);
        assert_eq!(loaded, original);
    }
}
