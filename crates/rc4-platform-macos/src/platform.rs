use std::mem::discriminant;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use rc4_platform::{Platform, PlatformError};
use rc4_proto::{ALL_ACTIONS, Action, DesktopState, StatePush};
use tokio::sync::broadcast;

use crate::chords::{self, Chord};
use crate::events::{self, MediaKey, Pointer};
use crate::hotkeys::{self, SpaceHotkeys};
use crate::kind::{MUSIC, SPOTIFY};
use crate::{apps, audio, brightness, nowplaying, system, window};

const TICK: Duration = Duration::from_millis(500);
const NOW_PLAYING_EVERY: u32 = 4;

/// Actions the core handles itself, or that need the hotkeys checked first.
/// power.lock and power.sleep are held back: the phone can neither unlock nor
/// wake the Mac again, so either leaves the user stuck until they reach the keyboard.
const NOT_PLATFORM: &[&str] = &["session.forget", "power.lock", "power.sleep"];

pub fn capabilities_for(hotkeys: &SpaceHotkeys) -> Vec<&'static str> {
    ALL_ACTIONS
        .iter()
        .copied()
        .filter(|a| !NOT_PLATFORM.contains(a))
        .filter(|a| match *a {
            "desktop.goto" => hotkeys.goto.iter().any(Option::is_some),
            _ => true,
        })
        .collect()
}

struct Shared {
    tx: broadcast::Sender<StatePush>,
    snapshot: Mutex<Vec<StatePush>>,
    players_running: Mutex<Vec<String>>,
}

impl Shared {
    /// Sends only when the value changed, unless `force` (an explicit `*.list`).
    fn publish(&self, state: StatePush, force: bool) {
        let mut snapshot = self
            .snapshot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match snapshot
            .iter_mut()
            .find(|s| discriminant(*s) == discriminant(&state))
        {
            Some(slot) if *slot == state && !force => return,
            Some(slot) => *slot = state.clone(),
            None => snapshot.push(state.clone()),
        }
        drop(snapshot);
        let _ = self.tx.send(state);
    }

    fn running_players(&self) -> Vec<String> {
        self.players_running
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn refresh_volume(&self) {
        if let Ok(v) = audio::get() {
            self.publish(StatePush::Volume(v), false);
        }
    }

    fn refresh_brightness(&self) {
        self.publish(StatePush::Brightness(brightness::get()), false);
    }

    fn refresh_apps(&self, force: bool) {
        let list = apps::list();
        let players: Vec<String> = list
            .iter()
            .filter(|a| a.app_id == MUSIC || a.app_id == SPOTIFY)
            .map(|a| a.app_id.clone())
            .collect();
        *self
            .players_running
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = players;
        self.publish(StatePush::Apps(list), force);
    }

    fn refresh_displays(&self, force: bool) {
        self.publish(StatePush::Displays(system::displays()), force);
    }

    fn refresh_now_playing(&self) {
        let players = self.running_players();
        if let Some(np) = nowplaying::query(&players) {
            self.publish(StatePush::NowPlaying(np), false);
        }
    }

    fn tick(&self, n: u32) {
        self.refresh_volume();
        self.refresh_brightness();
        if let Some(active) = apps::frontmost() {
            self.publish(StatePush::ActiveApp(active), false);
        }
        self.refresh_apps(false);
        self.publish(StatePush::Power(system::power()), false);
        self.refresh_displays(false);
        if n.is_multiple_of(NOW_PLAYING_EVERY) {
            self.refresh_now_playing();
        }
    }
}

pub struct MacPlatform {
    capabilities: Vec<&'static str>,
    shared: Arc<Shared>,
    pointer: Pointer,
    icons: apps::IconCache,
}

impl MacPlatform {
    /// Starts the watcher thread; it lives as long as the process.
    pub fn new() -> Self {
        let shared = Arc::new(Shared {
            tx: broadcast::channel(64).0,
            snapshot: Mutex::new(Vec::new()),
            players_running: Mutex::new(Vec::new()),
        });
        shared.publish(
            StatePush::Desktop(DesktopState {
                current: None,
                total: None,
            }),
            false,
        );
        shared.tick(0);
        let watcher = Arc::downgrade(&shared);
        thread::Builder::new()
            .name("rc4-macos-watcher".into())
            .spawn(move || {
                let mut n = 1u32;
                while let Some(shared) = watcher.upgrade() {
                    thread::sleep(TICK);
                    shared.tick(n);
                    n = n.wrapping_add(1);
                }
            })
            .expect("spawn watcher thread");
        Self {
            capabilities: capabilities_for(&SpaceHotkeys::load()),
            shared,
            pointer: Pointer::default(),
            icons: apps::IconCache::default(),
        }
    }

    pub fn accessibility_trusted() -> bool {
        events::accessibility_trusted()
    }

    /// Opens the system prompt that leads to Privacy & Security → Accessibility.
    pub fn request_accessibility() -> bool {
        events::request_accessibility_prompt()
    }

    fn set_brightness(&self, level: f64) -> Result<(), PlatformError> {
        brightness::set(level)?;
        self.shared.refresh_brightness();
        Ok(())
    }

    fn volume_changed(&self) -> Result<(), PlatformError> {
        self.shared.publish(StatePush::Volume(audio::get()?), false);
        Ok(())
    }
}

impl Default for MacPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl Platform for MacPlatform {
    fn capabilities(&self) -> Vec<&'static str> {
        self.capabilities.clone()
    }

    fn execute(&self, action: &Action) -> Result<(), PlatformError> {
        if let Some(chord) = chords::chord_for(action) {
            return events::post_chord(chord);
        }
        match *action {
            Action::VolumeSet { level } => {
                audio::set_level(level)?;
                self.volume_changed()
            }
            Action::VolumeStep { delta } => {
                audio::set_level(audio::get()?.level + delta)?;
                self.volume_changed()
            }
            Action::VolumeMute { muted } => {
                audio::set_muted(muted)?;
                self.volume_changed()
            }
            Action::BrightnessSet { level } => self.set_brightness(level),
            Action::MediaPlayPause => events::post_media_key(MediaKey::PlayPause),
            Action::MediaNext => events::post_media_key(MediaKey::Next),
            Action::MediaPrev => events::post_media_key(MediaKey::Previous),
            Action::MediaSeek { position_ms } => {
                if nowplaying::seek(&self.shared.running_players(), position_ms) {
                    Ok(())
                } else {
                    Err(PlatformError::Unsupported)
                }
            }
            Action::AppList => {
                self.shared.refresh_apps(true);
                Ok(())
            }
            Action::WindowMinimize => window::minimize_front(),
            Action::AppActivate { ref app_id } => apps::activate(app_id),
            Action::AppQuit { ref app_id } => apps::quit(app_id),
            Action::PointerMove { dx, dy } => self.pointer.move_by(dx, dy),
            Action::PointerScroll { dx, dy } => self.pointer.scroll(dx, dy),
            Action::PointerClick { button, count } => self.pointer.click(button, count),
            Action::PointerDown { button } => self.pointer.down(button),
            Action::PointerUp { button } => self.pointer.up(button),
            Action::DesktopNext => space(|h| h.right),
            Action::DesktopPrev => space(|h| h.left),
            Action::DesktopGoto { index } => {
                space(|h| h.goto.get(usize::from(index) - 1).copied().flatten())
            }
            Action::DesktopOverview => system::mission_control(None),
            Action::DesktopShowDesktop => system::mission_control(Some("1")),
            Action::DisplayList => {
                self.shared.refresh_displays(true);
                Ok(())
            }
            Action::PowerWake => system::wake(),
            Action::PowerScreenOff => {
                nowplaying::pause(&self.shared.running_players());
                system::pmset("displaysleepnow")
            }
            Action::PowerLock => events::post_chord(chords::LOCK_SCREEN),
            Action::PowerSleep { .. } => system::pmset("sleepnow"),
            Action::SessionForget => Ok(()),
            _ => Err(PlatformError::Unsupported),
        }
    }

    fn subscribe(&self) -> broadcast::Receiver<StatePush> {
        self.shared.tx.subscribe()
    }

    fn snapshot(&self) -> Vec<StatePush> {
        self.shared
            .snapshot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn icon_png(&self, app_id: &str) -> Option<Vec<u8>> {
        self.icons.get(app_id)
    }
}

fn space(pick: impl Fn(&SpaceHotkeys) -> Option<Chord>) -> Result<(), PlatformError> {
    events::ensure_trusted()?;
    let mut hotkeys = SpaceHotkeys::load();
    if pick(&hotkeys).is_none() && hotkeys::enable_arrows(&hotkeys) {
        hotkeys = SpaceHotkeys::load();
    }
    let chord = pick(&hotkeys).ok_or(PlatformError::Unsupported)?;
    events::post_chord(chord)
}
