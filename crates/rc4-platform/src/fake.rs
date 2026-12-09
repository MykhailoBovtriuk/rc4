use std::collections::HashMap;
use std::mem::discriminant;
use std::sync::Mutex;

use rc4_proto::{Action, StatePush, VolumeState};
use tokio::sync::broadcast;

use crate::{Platform, PlatformError};

const INITIAL_VOLUME: f64 = 0.30;

pub struct FakePlatform {
    capabilities: Vec<&'static str>,
    tx: broadcast::Sender<StatePush>,
    inner: Mutex<Inner>,
}

struct Inner {
    executed: Vec<Action>,
    fail_next: Option<PlatformError>,
    volume: VolumeState,
    snapshot: Vec<StatePush>,
    icons: HashMap<String, Vec<u8>>,
}

impl FakePlatform {
    pub fn new(capabilities: Vec<&'static str>) -> Self {
        let volume = VolumeState {
            level: INITIAL_VOLUME,
            muted: false,
        };
        Self {
            capabilities,
            tx: broadcast::channel(64).0,
            inner: Mutex::new(Inner {
                executed: Vec::new(),
                fail_next: None,
                snapshot: vec![StatePush::Volume(volume.clone())],
                icons: HashMap::new(),
                volume,
            }),
        }
    }

    pub fn executed(&self) -> Vec<Action> {
        self.lock().executed.clone()
    }

    pub fn push(&self, state: StatePush) {
        let mut inner = self.lock();
        record(&mut inner.snapshot, state.clone());
        let _ = self.tx.send(state);
    }

    pub fn set_icon(&self, app_id: &str, png: Vec<u8>) {
        self.lock().icons.insert(app_id.to_string(), png);
    }

    pub fn fail_next(&self, error: PlatformError) {
        self.lock().fail_next = Some(error);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn record(snapshot: &mut Vec<StatePush>, state: StatePush) {
    match snapshot
        .iter_mut()
        .find(|s| discriminant(*s) == discriminant(&state))
    {
        Some(slot) => *slot = state,
        None => snapshot.push(state),
    }
}

impl Platform for FakePlatform {
    fn capabilities(&self) -> Vec<&'static str> {
        self.capabilities.clone()
    }

    fn execute(&self, action: &Action) -> Result<(), PlatformError> {
        let mut inner = self.lock();
        if let Some(e) = inner.fail_next.take() {
            return Err(e);
        }
        inner.executed.push(action.clone());
        let volume = match *action {
            Action::VolumeSet { level } => Some(VolumeState {
                level: level.clamp(0.0, 1.0),
                ..inner.volume
            }),
            Action::VolumeStep { delta } => Some(VolumeState {
                level: (inner.volume.level + delta).clamp(0.0, 1.0),
                ..inner.volume
            }),
            Action::VolumeMute { muted } => Some(VolumeState {
                muted,
                ..inner.volume
            }),
            _ => None,
        };
        if let Some(v) = volume {
            inner.volume = v.clone();
            let state = StatePush::Volume(v);
            record(&mut inner.snapshot, state.clone());
            let _ = self.tx.send(state);
        }
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<StatePush> {
        self.tx.subscribe()
    }

    fn snapshot(&self) -> Vec<StatePush> {
        self.lock().snapshot.clone()
    }

    fn icon_png(&self, app_id: &str) -> Option<Vec<u8>> {
        self.lock().icons.get(app_id).cloned()
    }
}
