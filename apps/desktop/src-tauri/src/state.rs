use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use rc4_agent::Agent;
use rc4_core::session::Approver;
use semver::Version;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::crash::note;
use crate::i18n::{Locale, for_tag};
use crate::settings::Settings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ask {
    pub name: String,
    pub code: String,
}

pub struct Shared {
    pub agent: OnceLock<Arc<Agent>>,
    pub settings_path: PathBuf,
    pub settings: Mutex<Settings>,
    pub ask: Mutex<Option<Ask>>,
    /// Set when a phone finished pairing; the first-run window then shows «Done».
    pub paired_name: Mutex<Option<String>>,
    pub connected: Mutex<HashMap<[u8; 32], String>>,
    pub mdns: Mutex<Option<rc4_agent::mdns::Announcement>>,
    /// A newer version than this one, once a check has found it.
    pub update: Mutex<Option<Version>>,
    /// Set at start when this build is an update rc4 just installed.
    pub updated_to: Mutex<Option<Version>>,
    /// What changed in `update` since this version, point by point.
    pub update_notes: Mutex<Vec<String>>,
    /// How far the download and install of `update` got.
    pub update_progress: Mutex<crate::update::Progress>,
    /// What the updater must remember across restarts.
    pub update_memory: PathBuf,
    /// Wakes the update loop when its switches change.
    pub update_wake: tokio::sync::Notify,
}

impl Shared {
    /// Read on every use: the language can change while rc4 runs.
    pub fn locale(&self) -> &'static Locale {
        for_tag(get(&self.settings).language.tag())
    }

    pub fn agent(&self) -> Result<&Arc<Agent>, String> {
        self.agent
            .get()
            .ok_or_else(|| "the agent is not running".to_string())
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn get<T: Clone>(m: &Mutex<T>) -> T {
    lock(m).clone()
}

pub fn set<T>(m: &Mutex<T>, value: T) {
    *lock(m) = value;
}

pub fn with<T, R>(m: &Mutex<T>, f: impl FnOnce(&mut T) -> R) -> R {
    f(&mut lock(m))
}

pub const CHANGED: &str = "rc4://changed";

/// Session callbacks arrive on the agent's worker threads; everything that touches windows or
/// the menu goes through `AppHandle`, which hands it to the main thread.
pub struct DesktopApprover {
    pub app: AppHandle,
}

impl DesktopApprover {
    fn shared(&self) -> tauri::State<'_, Shared> {
        self.app.state::<Shared>()
    }

    fn changed(&self) {
        let _ = self.app.emit(CHANGED, ());
        crate::tray_menu::refresh_tray(&self.app);
    }
}

impl Approver for DesktopApprover {
    fn show_code(&self, device_name: &str, code: &str) -> bool {
        note(&format!("{device_name:?} wants to connect: code shown"));
        set(&self.shared().paired_name, None);
        set(
            &self.shared().ask,
            Some(Ask {
                name: device_name.to_string(),
                code: code.to_string(),
            }),
        );
        crate::app::show_onboarding(&self.app, true);
        self.changed();
        true
    }

    fn finished(&self, device_name: &str, accepted: bool) {
        note(&if accepted {
            format!("{device_name:?} typed the right code")
        } else {
            format!("{device_name:?} was refused: wrong code or no answer in time")
        });
        let shared = self.shared();
        set(&shared.ask, None);
        if accepted {
            set(&shared.paired_name, Some(device_name.to_string()));
            if get(&shared.settings).notify_on_connect {
                crate::app::notify(
                    &self.app,
                    &shared.locale().with("notifyConnected", "name", device_name),
                );
            }
        }
        self.changed();
    }

    fn connected(&self, key: &[u8; 32], device_name: &str) {
        note(&format!("{device_name:?} connected"));
        with(&self.shared().connected, |m| {
            m.insert(*key, device_name.to_string())
        });
        self.changed();
    }

    fn disconnected(&self, key: &[u8; 32]) {
        // Already gone from the list when the person removed the phone in Settings.
        if let Some(name) = with(&self.shared().connected, |m| m.remove(key)) {
            note(&format!("{name:?} disconnected"));
        }
        self.changed();
    }

    fn forgotten(&self, device_name: &str) {
        note(&format!(
            "{device_name:?} was disconnected from the phone and forgotten"
        ));
        let shared = self.shared();
        if get(&shared.settings).notify_on_connect {
            crate::app::notify(
                &self.app,
                &shared
                    .locale()
                    .with("notifyDisconnected", "name", device_name),
            );
        }
    }
}
