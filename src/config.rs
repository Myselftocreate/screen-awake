//! Small, explicit TOML persistence layer. No desktop settings daemon is required.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppSettings {
    #[serde(default)]
    pub restore_enabled: bool,
    #[serde(default)]
    pub autostart: bool,
}

#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn from_xdg() -> Self {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from(".config"));
        Self {
            path: base.join("screen-awake").join("settings.toml"),
        }
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> AppSettings {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, settings: &AppSettings) -> io::Result<()> {
        let parent = self.path.parent().expect("settings path has a parent");
        fs::create_dir_all(parent)?;
        let temporary = self.path.with_extension("toml.tmp");
        fs::write(
            &temporary,
            toml::to_string_pretty(settings).expect("settings serialize"),
        )?;
        fs::rename(temporary, &self.path)
    }
}

/// Installs/removes this application's user-only XDG autostart entry.
pub fn set_autostart(enabled: bool) -> io::Result<()> {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from(".config"));
    let path = base.join("autostart/io.github.screenawake.ScreenAwake.desktop");
    if enabled {
        let parent = path.parent().expect("autostart path has a parent");
        fs::create_dir_all(parent)?;
        fs::write(
            path,
            include_str!("../data/io.github.screenawake.ScreenAwake.desktop"),
        )
    } else if path.exists() {
        fs::remove_file(path)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::at(directory.path().join("settings.toml"));
        let saved = AppSettings {
            restore_enabled: true,
            autostart: true,
        };
        store.save(&saved).unwrap();
        assert_eq!(store.load(), saved);
    }
}
