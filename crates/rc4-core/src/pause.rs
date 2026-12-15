use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rc4_platform::{Platform, PlatformError};
use rc4_proto::{Action, StatePush};
use tokio::sync::broadcast;

/// Wraps the OS adapter with the switches of the desktop app: «Accept commands» and natural
/// scrolling on the phone trackpad.
pub struct PausablePlatform {
    inner: Arc<dyn Platform>,
    paused: AtomicBool,
    natural_scroll: AtomicBool,
}

impl PausablePlatform {
    pub fn new(inner: Arc<dyn Platform>) -> Self {
        Self {
            inner,
            paused: AtomicBool::new(false),
            natural_scroll: AtomicBool::new(true),
        }
    }

    pub fn set_paused(&self, on: bool) {
        self.paused.store(on, Ordering::Relaxed);
    }

    pub fn paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn set_natural_scroll(&self, on: bool) {
        self.natural_scroll.store(on, Ordering::Relaxed);
    }
}

impl Platform for PausablePlatform {
    fn capabilities(&self) -> Vec<&'static str> {
        self.inner.capabilities()
    }

    fn execute(&self, action: &Action) -> Result<(), PlatformError> {
        if self.paused() {
            return Err(PlatformError::Permission("paused".into()));
        }
        match action {
            Action::PointerScroll { dx, dy } if !self.natural_scroll.load(Ordering::Relaxed) => {
                self.inner
                    .execute(&Action::PointerScroll { dx: -dx, dy: -dy })
            }
            _ => self.inner.execute(action),
        }
    }

    fn subscribe(&self) -> broadcast::Receiver<StatePush> {
        self.inner.subscribe()
    }

    fn snapshot(&self) -> Vec<StatePush> {
        self.inner.snapshot()
    }

    fn icon_png(&self, app_id: &str) -> Option<Vec<u8>> {
        self.inner.icon_png(app_id)
    }
}
