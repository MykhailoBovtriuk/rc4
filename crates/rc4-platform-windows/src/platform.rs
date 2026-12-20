use std::mem::discriminant;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use rc4_platform::{Platform, PlatformError};
use rc4_proto::{ALL_ACTIONS, Action, BrightnessState, StatePush};
use tokio::sync::broadcast;

use crate::apps::{self, Apps};
use crate::brightness_scale::{from_percent, to_percent};
use crate::chords::{self, vk};
use crate::desktops::steps_to;
use crate::input::{self, Pointer};
use crate::win::{com_init, make_dpi_aware};
use crate::{audio, brightness, media, system};

const TICK: Duration = Duration::from_millis(500);
const FIRST_TICK_WAIT: Duration = Duration::from_secs(5);
const NOW_PLAYING_EVERY: u32 = 2;
const DESKTOP_STEP_PAUSE: Duration = Duration::from_millis(60);

/// Actions the core handles itself, or that would strand the user: the phone
/// can neither unlock the PC nor wake it from sleep.
const NOT_PLATFORM: &[&str] = &["session.forget", "power.lock", "power.sleep"];

pub fn capabilities(desktops_readable: bool) -> Vec<&'static str> {
    ALL_ACTIONS
        .iter()
        .copied()
        .filter(|a| !NOT_PLATFORM.contains(a))
        .filter(|a| *a != "desktop.goto" || desktops_readable)
        .collect()
}

struct Shared {
    tx: broadcast::Sender<StatePush>,
    snapshot: Mutex<Vec<StatePush>>,
    apps: Apps,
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

    fn refresh_volume(&self) {
        if let Ok(v) = audio::get() {
            self.publish(StatePush::Volume(v), false);
        }
    }

    fn refresh_brightness(&self) {
        self.publish(StatePush::Brightness(brightness::get()), false);
    }

    fn tick(&self, n: u32) {
        self.refresh_volume();
        self.refresh_brightness();
        if let Some(active) = self.apps.frontmost() {
            self.publish(StatePush::ActiveApp(active), false);
        }
        self.publish(StatePush::Apps(self.apps.list()), false);
        self.publish(StatePush::Desktop(system::desktops()), false);
        self.publish(StatePush::Power(system::power()), false);
        self.publish(StatePush::Displays(system::displays()), false);
        if n.is_multiple_of(NOW_PLAYING_EVERY)
            && let Some(np) = media::now_playing()
        {
            self.publish(StatePush::NowPlaying(np), false);
        }
    }
}

pub struct WindowsPlatform {
    capabilities: Vec<&'static str>,
    shared: Arc<Shared>,
    pointer: Pointer,
}

impl WindowsPlatform {
    /// Starts the watcher thread; it lives as long as the process.
    ///
    /// Touches no COM on the calling thread: the desktop app calls this on its UI thread, which
    /// the window library needs as a single-threaded apartment. Every COM call runs on the
    /// watcher thread or on the thread of the action that needs it.
    pub fn new() -> Self {
        make_dpi_aware();
        let shared = Arc::new(Shared {
            tx: broadcast::channel(64).0,
            snapshot: Mutex::new(Vec::new()),
            apps: Apps::default(),
        });
        let (first_tick_done, first_tick) = mpsc::channel();
        let watcher = Arc::downgrade(&shared);
        thread::Builder::new()
            .name("rc4-windows-watcher".into())
            .spawn(move || {
                com_init();
                let mut n = 0u32;
                while let Some(shared) = watcher.upgrade() {
                    shared.tick(n);
                    if n == 0 {
                        let _ = first_tick_done.send(());
                    }
                    drop(shared);
                    thread::sleep(TICK);
                    n = n.wrapping_add(1);
                }
            })
            .expect("spawn watcher thread");
        // The first snapshot is ready before anyone asks for it, as when it ran here.
        let _ = first_tick.recv_timeout(FIRST_TICK_WAIT);
        Self {
            capabilities: capabilities(system::desktops().total.is_some()),
            shared,
            pointer: Pointer::default(),
        }
    }

    fn volume_changed(&self) -> Result<(), PlatformError> {
        self.shared.publish(StatePush::Volume(audio::get()?), false);
        Ok(())
    }

    fn goto_desktop(&self, index: u8) -> Result<(), PlatformError> {
        let steps = steps_to(&system::desktops(), index).ok_or(PlatformError::Unsupported)?;
        let chord = if steps > 0 {
            chords::DESKTOP_NEXT
        } else {
            chords::DESKTOP_PREV
        };
        for _ in 0..steps.unsigned_abs() {
            input::post_chord(chord)?;
            thread::sleep(DESKTOP_STEP_PAUSE);
        }
        self.shared
            .publish(StatePush::Desktop(system::desktops()), false);
        Ok(())
    }

    fn execute_other(&self, action: &Action) -> Result<(), PlatformError> {
        match *action {
            Action::BrightnessSet { level } => {
                brightness::set(level)?;
                // WMI may still report the old value for a moment; the next tick reads the real one.
                let level = from_percent(to_percent(level));
                self.shared.publish(
                    StatePush::Brightness(Some(BrightnessState { level })),
                    false,
                );
                Ok(())
            }
            Action::MediaPlayPause => input::media_key(vk::MEDIA_PLAY_PAUSE),
            Action::MediaNext => input::media_key(vk::MEDIA_NEXT),
            Action::MediaPrev => input::media_key(vk::MEDIA_PREV),
            Action::MediaSeek { position_ms } => {
                if media::seek(position_ms) {
                    Ok(())
                } else {
                    Err(PlatformError::Unsupported)
                }
            }
            Action::AppList => {
                self.shared
                    .publish(StatePush::Apps(self.shared.apps.list()), true);
                Ok(())
            }
            Action::AppActivate { ref app_id } => apps::activate(app_id),
            Action::AppQuit { ref app_id } => apps::quit(app_id),
            Action::WindowMinimize => apps::minimize_front(),
            Action::DesktopGoto { index } => self.goto_desktop(index),
            Action::DisplayList => {
                self.shared
                    .publish(StatePush::Displays(system::displays()), true);
                Ok(())
            }
            Action::PowerWake => system::wake(),
            Action::PowerScreenOff => system::screen_off(),
            Action::PowerLock => system::lock(),
            Action::PowerSleep { .. } => system::sleep(),
            Action::SessionForget => Ok(()),
            _ => Err(PlatformError::Unsupported),
        }
    }
}

impl Default for WindowsPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl Platform for WindowsPlatform {
    fn capabilities(&self) -> Vec<&'static str> {
        self.capabilities.clone()
    }

    fn execute(&self, action: &Action) -> Result<(), PlatformError> {
        if let Some(chord) = chords::chord_for(action) {
            return input::post_chord(chord);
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
            Action::PointerMove { dx, dy } => input::move_by(dx, dy),
            Action::PointerScroll { dx, dy } => self.pointer.scroll(dx, dy),
            Action::PointerClick { button, count } => input::click(button, count),
            Action::PointerDown { button } => input::down(button),
            Action::PointerUp { button } => input::up(button),
            _ => self.execute_other(action),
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
        self.shared.apps.icon_png(app_id)
    }
}
