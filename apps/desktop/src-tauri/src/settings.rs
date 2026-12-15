use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each field is an independent on/off setting"
)]
pub struct Settings {
    pub autostart: bool,
    pub show_in_dock: bool,
    pub notify_on_connect: bool,
    pub natural_scroll: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autostart: true,
            show_in_dock: false,
            notify_on_connect: true,
            natural_scroll: true,
        }
    }
}

impl Settings {
    /// A missing or damaged file gives the defaults: losing toggles is better than not starting.
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(self, path: &Path) -> io::Result<()> {
        std::fs::write(path, serde_json::to_vec_pretty(&self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_damaged_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        assert_eq!(Settings::load(&path), Settings::default());
        std::fs::write(&path, b"{oops").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
    }

    #[test]
    fn round_trips_and_fills_missing_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, br#"{"showInDock":true}"#).unwrap();
        let s = Settings::load(&path);
        assert!(s.show_in_dock && s.autostart && s.natural_scroll);
        let changed = Settings {
            natural_scroll: false,
            ..s
        };
        changed.save(&path).unwrap();
        assert_eq!(Settings::load(&path), changed);
    }
}
