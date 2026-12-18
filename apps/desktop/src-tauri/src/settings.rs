use std::io;
use std::path::Path;

use rc4_proto::Language;
use serde::{Deserialize, Serialize};

use crate::theme::ThemeChoice;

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
    pub auto_update: bool,
    /// Counts only together with `auto_update`; see [`Settings::wants_beta`].
    pub beta_updates: bool,
    pub language: Language,
    pub theme: ThemeChoice,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autostart: true,
            show_in_dock: false,
            notify_on_connect: true,
            natural_scroll: true,
            auto_update: false,
            beta_updates: false,
            language: Language::default(),
            theme: ThemeChoice::default(),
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

    /// The beta switch is hidden while automatic updates are off, so it must not act then.
    pub fn wants_beta(self) -> bool {
        self.auto_update && self.beta_updates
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
    fn beta_counts_only_with_automatic_updates() {
        let mut s = Settings {
            beta_updates: true,
            ..Settings::default()
        };
        assert!(!s.wants_beta());
        s.auto_update = true;
        assert!(s.wants_beta());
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

    #[test]
    fn language_is_english_until_chosen_and_then_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        // A file from a version without the language setting.
        std::fs::write(&path, br#"{"showInDock":true}"#).unwrap();
        let mut s = Settings::load(&path);
        assert_eq!(s.language.tag(), "en");
        for (language, tag) in [(Language::Uk, "uk"), (Language::Nl, "nl")] {
            s.language = language;
            s.save(&path).unwrap();
            assert_eq!(Settings::load(&path).language.tag(), tag);
        }
    }

    #[test]
    fn unknown_language_gives_english_and_keeps_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, br#"{"language":"xx","showInDock":true}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.language, Language::En);
        assert!(s.show_in_dock);
    }

    #[test]
    fn theme_follows_the_system_until_chosen_and_then_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        for unset in [
            r#"{"showInDock":true}"#,
            r#"{"theme":"sepia","showInDock":true}"#,
        ] {
            std::fs::write(&path, unset).unwrap();
            let s = Settings::load(&path);
            assert_eq!(s.theme, ThemeChoice::System);
            assert!(s.show_in_dock);
        }
        for theme in [ThemeChoice::Light, ThemeChoice::Dark, ThemeChoice::System] {
            let s = Settings {
                theme,
                ..Settings::default()
            };
            s.save(&path).unwrap();
            assert_eq!(Settings::load(&path), s);
        }
    }
}
