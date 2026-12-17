//! User settings stored as JSON in the application configuration directory.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::zoom::{DEFAULT_ZOOM, Zoom};

/// File name of the settings in the application configuration directory.
pub(crate) const SETTINGS_FILE_NAME: &str = "settings.json";

/// Extension of the temporary file that [`save`] renames over the settings file.
const TEMPORARY_EXTENSION: &str = "json.tmp";

/// Settings that persist across launches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Settings {
    /// Zoom factor of the Slack webview.
    pub(crate) zoom: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self { zoom: DEFAULT_ZOOM }
    }
}

impl Settings {
    /// The stored zoom factor, clamped to the supported range.
    pub(crate) fn zoom(&self) -> Zoom {
        Zoom::new(self.zoom)
    }
}

/// Reads the settings at `path`. A missing or unreadable file yields the default settings, so a
/// corrupt file never prevents the application from starting.
pub(crate) fn load(path: &Path) -> Settings {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
            log::warn!("ignoring invalid settings in {}: {error}", path.display());
            Settings::default()
        }),
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                log::warn!("failed to read settings from {}: {error}", path.display());
            }
            Settings::default()
        }
    }
}

/// Writes `settings` to `path`. Writes a temporary file first and renames it, so a crash never
/// leaves a truncated settings file.
pub(crate) fn save(path: &Path, settings: &Settings) -> Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    let temporary = path.with_extension(TEMPORARY_EXTENSION);
    fs::write(&temporary, serde_json::to_vec_pretty(settings)?)?;
    fs::rename(&temporary, path)?;
    Ok(())
}

/// Settings shared by the menu handlers, with the file they persist to.
#[derive(Debug)]
pub(crate) struct SettingsStore {
    path: PathBuf,
    settings: Mutex<Settings>,
}

impl SettingsStore {
    /// Loads the settings from `path`.
    pub(crate) fn load(path: PathBuf) -> Self {
        let settings = load(&path);
        Self {
            path,
            settings: Mutex::new(settings),
        }
    }

    /// A copy of the current settings.
    pub(crate) fn get(&self) -> Settings {
        self.settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Applies `change` to the settings and writes them to disk. Returns the new settings.
    pub(crate) fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<Settings> {
        let mut settings = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut settings);
        save(&self.path, &settings)?;
        Ok(settings.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_returns_defaults_for_a_missing_file() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            load(&directory.path().join(SETTINGS_FILE_NAME)),
            Settings::default()
        );
    }

    #[test]
    fn load_returns_defaults_for_invalid_json() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(SETTINGS_FILE_NAME);
        fs::write(&path, "{ not json").unwrap();

        assert_eq!(load(&path), Settings::default());
    }

    #[test]
    fn load_fills_missing_fields_with_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(SETTINGS_FILE_NAME);
        fs::write(&path, "{}").unwrap();

        assert_eq!(load(&path), Settings::default());
    }

    #[test]
    fn save_then_load_round_trips_and_creates_directories() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("nested").join(SETTINGS_FILE_NAME);
        let settings = Settings { zoom: 1.25 };

        save(&path, &settings).unwrap();

        assert_eq!(load(&path), settings);
        assert!(!path.with_extension(TEMPORARY_EXTENSION).exists());
    }

    #[test]
    fn zoom_is_clamped_when_read() {
        let settings = Settings { zoom: 42.0 };
        assert_eq!(settings.zoom(), Zoom::new(42.0));
    }

    #[test]
    fn store_update_persists_the_change() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(SETTINGS_FILE_NAME);
        let store = SettingsStore::load(path.clone());

        let updated = store.update(|settings| settings.zoom = 1.5).unwrap();

        assert!((updated.zoom - 1.5).abs() < f64::EPSILON);
        assert_eq!(store.get(), updated);
        assert_eq!(load(&path), updated);
    }
}
