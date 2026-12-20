use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{Action, Button};
use crate::error::ErrorCode;

const MAX_SEEK_MS: u64 = 86_400_000;
const MAX_POINTER_DELTA: f64 = 2000.0;
const MAX_APP_ID_CHARS: usize = 512;

const UNIT_ACTIONS: &[Action] = &[
    Action::MediaPlayPause,
    Action::MediaNext,
    Action::MediaPrev,
    Action::AppList,
    Action::WindowFullscreen,
    Action::WindowMinimize,
    Action::WindowNew,
    Action::WindowClose,
    Action::EditUndo,
    Action::EditRedo,
    Action::EditFind,
    Action::EditSave,
    Action::BrowserTabNext,
    Action::BrowserTabPrev,
    Action::BrowserTabNew,
    Action::BrowserTabClose,
    Action::DesktopNext,
    Action::DesktopPrev,
    Action::DesktopOverview,
    Action::DesktopShowDesktop,
    Action::DisplayList,
    Action::PowerWake,
    Action::PowerScreenOff,
    Action::PowerLock,
    Action::SessionForget,
];

type ParseError = (ErrorCode, String);

#[derive(Deserialize)]
struct Level {
    level: f64,
}

#[derive(Deserialize)]
struct Delta {
    delta: f64,
}

#[derive(Deserialize)]
struct Muted {
    muted: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Seek {
    position_ms: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppId {
    app_id: String,
}

#[derive(Deserialize)]
struct Offset {
    dx: f64,
    dy: f64,
}

#[derive(Deserialize)]
struct Click {
    button: Button,
    count: u8,
}

#[derive(Deserialize)]
struct Press {
    button: Button,
}

#[derive(Deserialize)]
struct Goto {
    index: u8,
}

#[derive(Deserialize)]
struct Confirm {
    confirm: bool,
}

fn args<T: DeserializeOwned>(name: &str, args: Option<Value>) -> Result<T, ParseError> {
    serde_json::from_value(args.unwrap_or(Value::Null))
        .map_err(|e| (ErrorCode::InvalidArgs, format!("{name}: invalid args: {e}")))
}

fn invalid(name: &str, why: &str) -> ParseError {
    (ErrorCode::InvalidArgs, format!("{name}: {why}"))
}

impl Action {
    /// Args of argument-less actions are ignored so newer remotes can add some.
    pub fn parse(name: &str, raw: Option<Value>) -> Result<Self, ParseError> {
        let action = match name {
            "volume.set" => Self::VolumeSet {
                level: args::<Level>(name, raw)?.level,
            },
            "brightness.set" => Self::BrightnessSet {
                level: args::<Level>(name, raw)?.level,
            },
            "volume.step" => Self::VolumeStep {
                delta: args::<Delta>(name, raw)?.delta,
            },
            "volume.mute" => Self::VolumeMute {
                muted: args::<Muted>(name, raw)?.muted,
            },
            "media.seek" => Self::MediaSeek {
                position_ms: args::<Seek>(name, raw)?.position_ms,
            },
            "app.activate" => Self::AppActivate {
                app_id: args::<AppId>(name, raw)?.app_id,
            },
            "app.quit" => Self::AppQuit {
                app_id: args::<AppId>(name, raw)?.app_id,
            },
            "pointer.move" => {
                let Offset { dx, dy } = args(name, raw)?;
                Self::PointerMove { dx, dy }
            }
            "pointer.scroll" => {
                let Offset { dx, dy } = args(name, raw)?;
                Self::PointerScroll { dx, dy }
            }
            "pointer.click" => {
                let Click { button, count } = args(name, raw)?;
                Self::PointerClick { button, count }
            }
            "pointer.down" => Self::PointerDown {
                button: args::<Press>(name, raw)?.button,
            },
            "pointer.up" => Self::PointerUp {
                button: args::<Press>(name, raw)?.button,
            },
            "desktop.goto" => Self::DesktopGoto {
                index: args::<Goto>(name, raw)?.index,
            },
            "power.sleep" => Self::PowerSleep {
                confirm: args::<Confirm>(name, raw)?.confirm,
            },
            _ => UNIT_ACTIONS
                .iter()
                .find(|a| a.name() == name)
                .cloned()
                .ok_or_else(|| (ErrorCode::Unsupported, format!("unknown action `{name}`")))?,
        };
        action.validate()?;
        Ok(action)
    }

    fn validate(&self) -> Result<(), ParseError> {
        let name = self.name();
        let pointer_ok = |d: f64| d.abs() <= MAX_POINTER_DELTA;
        match self {
            Self::VolumeSet { level } | Self::BrightnessSet { level }
                if !(0.0..=1.0).contains(level) =>
            {
                Err(invalid(name, "level must be within 0..=1"))
            }
            Self::VolumeStep { delta } if !(-1.0..=1.0).contains(delta) || *delta == 0.0 => {
                Err(invalid(name, "delta must be within -1..=1 and not 0"))
            }
            Self::MediaSeek { position_ms } if *position_ms > MAX_SEEK_MS => {
                Err(invalid(name, "positionMs is above 24 h"))
            }
            Self::AppActivate { app_id } | Self::AppQuit { app_id }
                if !(1..=MAX_APP_ID_CHARS).contains(&app_id.chars().count()) =>
            {
                Err(invalid(name, "appId must be 1..=512 characters"))
            }
            Self::PointerMove { dx, dy } | Self::PointerScroll { dx, dy }
                if !pointer_ok(*dx) || !pointer_ok(*dy) =>
            {
                Err(invalid(name, "dx and dy must be within ±2000"))
            }
            Self::PointerClick { count, .. } if !(1..=2).contains(count) => {
                Err(invalid(name, "count must be 1 or 2"))
            }
            Self::DesktopGoto { index } if !(1..=16).contains(index) => {
                Err(invalid(name, "index must be within 1..=16"))
            }
            Self::PowerSleep { confirm: false } => Err(invalid(name, "confirm must be true")),
            _ => Ok(()),
        }
    }
}
