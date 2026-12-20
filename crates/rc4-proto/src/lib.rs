#![forbid(unsafe_code)]

mod action;
mod envelope;
mod error;
mod hello;
mod language;
mod state;
mod theme;

pub use action::{ALL_ACTIONS, Action, Button};
pub use envelope::{Incoming, IncomingFrame, Outgoing, OutgoingFrame, decode_incoming};
pub use error::{ErrorCode, ErrorMsg};
pub use hello::{Hello, Os};
pub use language::Language;
pub use state::{
    ActiveApp, AppInfo, AppKind, BrightnessState, DesktopState, DisplayInfo, NowPlaying,
    PowerState, StatePush, VolumeState,
};
pub use theme::Theme;

pub const PROTOCOL_VERSION: u16 = 1;

/// Noise caps a transport message at 65 535 bytes including the 16-byte tag.
pub const MAX_MESSAGE_BYTES: usize = 60_000;
