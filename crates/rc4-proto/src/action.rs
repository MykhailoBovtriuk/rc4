use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::ErrorCode;

const MAX_SEEK_MS: u64 = 86_400_000;
const MAX_POINTER_DELTA: f64 = 2000.0;
const MAX_APP_ID_CHARS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Right,
    Middle,
}

// Serialize only feeds the JSON Schema. Decoding goes through `Action::parse`,
// which also applies the checks the schema cannot express (`delta != 0`,
// `confirm == true`).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "action", content = "args")]
pub enum Action {
    #[serde(rename = "volume.set")]
    VolumeSet {
        #[schemars(range(min = 0.0, max = 1.0))]
        level: f64,
    },
    #[serde(rename = "volume.step")]
    VolumeStep {
        #[schemars(range(min = -1.0, max = 1.0))]
        delta: f64,
    },
    #[serde(rename = "volume.mute")]
    VolumeMute { muted: bool },
    #[serde(rename = "media.playPause")]
    MediaPlayPause,
    #[serde(rename = "media.next")]
    MediaNext,
    #[serde(rename = "media.prev")]
    MediaPrev,
    #[serde(rename = "media.seek")]
    MediaSeek {
        #[serde(rename = "positionMs")]
        #[schemars(range(max = 86_400_000))]
        position_ms: u64,
    },
    #[serde(rename = "app.list")]
    AppList,
    #[serde(rename = "app.activate")]
    AppActivate {
        #[serde(rename = "appId")]
        #[schemars(length(min = 1, max = 512))]
        app_id: String,
    },
    #[serde(rename = "app.quit")]
    AppQuit {
        #[serde(rename = "appId")]
        #[schemars(length(min = 1, max = 512))]
        app_id: String,
    },
    #[serde(rename = "window.fullscreen")]
    WindowFullscreen,
    #[serde(rename = "window.minimize")]
    WindowMinimize,
    #[serde(rename = "window.new")]
    WindowNew,
    #[serde(rename = "window.close")]
    WindowClose,
    #[serde(rename = "edit.undo")]
    EditUndo,
    #[serde(rename = "edit.redo")]
    EditRedo,
    #[serde(rename = "edit.find")]
    EditFind,
    #[serde(rename = "edit.save")]
    EditSave,
    #[serde(rename = "browser.tabNext")]
    BrowserTabNext,
    #[serde(rename = "browser.tabPrev")]
    BrowserTabPrev,
    #[serde(rename = "browser.tabNew")]
    BrowserTabNew,
    #[serde(rename = "browser.tabClose")]
    BrowserTabClose,
    #[serde(rename = "pointer.move")]
    PointerMove {
        #[schemars(range(min = -2000.0, max = 2000.0))]
        dx: f64,
        #[schemars(range(min = -2000.0, max = 2000.0))]
        dy: f64,
    },
    #[serde(rename = "pointer.scroll")]
    PointerScroll {
        #[schemars(range(min = -2000.0, max = 2000.0))]
        dx: f64,
        #[schemars(range(min = -2000.0, max = 2000.0))]
        dy: f64,
    },
    #[serde(rename = "pointer.click")]
    PointerClick {
        button: Button,
        #[schemars(range(min = 1, max = 2))]
        count: u8,
    },
    #[serde(rename = "pointer.down")]
    PointerDown { button: Button },
    #[serde(rename = "pointer.up")]
    PointerUp { button: Button },
    #[serde(rename = "desktop.next")]
    DesktopNext,
    #[serde(rename = "desktop.prev")]
    DesktopPrev,
    #[serde(rename = "desktop.overview")]
    DesktopOverview,
    #[serde(rename = "desktop.showDesktop")]
    DesktopShowDesktop,
    #[serde(rename = "desktop.goto")]
    DesktopGoto {
        #[schemars(range(min = 1, max = 16))]
        index: u8,
    },
    #[serde(rename = "display.list")]
    DisplayList,
    #[serde(rename = "power.wake")]
    PowerWake,
    #[serde(rename = "power.screenOff")]
    PowerScreenOff,
    #[serde(rename = "power.lock")]
    PowerLock,
    #[serde(rename = "power.sleep")]
    PowerSleep { confirm: bool },
    #[serde(rename = "session.forget")]
    SessionForget,
}

pub const ALL_ACTIONS: &[&str] = &[
    "volume.set",
    "volume.step",
    "volume.mute",
    "media.playPause",
    "media.next",
    "media.prev",
    "media.seek",
    "app.list",
    "app.activate",
    "app.quit",
    "window.fullscreen",
    "window.minimize",
    "window.new",
    "window.close",
    "edit.undo",
    "edit.redo",
    "edit.find",
    "edit.save",
    "browser.tabNext",
    "browser.tabPrev",
    "browser.tabNew",
    "browser.tabClose",
    "pointer.move",
    "pointer.scroll",
    "pointer.click",
    "pointer.down",
    "pointer.up",
    "desktop.next",
    "desktop.prev",
    "desktop.overview",
    "desktop.showDesktop",
    "desktop.goto",
    "display.list",
    "power.wake",
    "power.screenOff",
    "power.lock",
    "power.sleep",
    "session.forget",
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
    pub fn parse(name: &str, raw: Option<Value>) -> Result<Action, ParseError> {
        let action = match name {
            "volume.set" => Action::VolumeSet {
                level: args::<Level>(name, raw)?.level,
            },
            "volume.step" => Action::VolumeStep {
                delta: args::<Delta>(name, raw)?.delta,
            },
            "volume.mute" => Action::VolumeMute {
                muted: args::<Muted>(name, raw)?.muted,
            },
            "media.playPause" => Action::MediaPlayPause,
            "media.next" => Action::MediaNext,
            "media.prev" => Action::MediaPrev,
            "media.seek" => Action::MediaSeek {
                position_ms: args::<Seek>(name, raw)?.position_ms,
            },
            "app.list" => Action::AppList,
            "app.activate" => Action::AppActivate {
                app_id: args::<AppId>(name, raw)?.app_id,
            },
            "app.quit" => Action::AppQuit {
                app_id: args::<AppId>(name, raw)?.app_id,
            },
            "window.fullscreen" => Action::WindowFullscreen,
            "window.minimize" => Action::WindowMinimize,
            "window.new" => Action::WindowNew,
            "window.close" => Action::WindowClose,
            "edit.undo" => Action::EditUndo,
            "edit.redo" => Action::EditRedo,
            "edit.find" => Action::EditFind,
            "edit.save" => Action::EditSave,
            "browser.tabNext" => Action::BrowserTabNext,
            "browser.tabPrev" => Action::BrowserTabPrev,
            "browser.tabNew" => Action::BrowserTabNew,
            "browser.tabClose" => Action::BrowserTabClose,
            "pointer.move" => {
                let Offset { dx, dy } = args(name, raw)?;
                Action::PointerMove { dx, dy }
            }
            "pointer.scroll" => {
                let Offset { dx, dy } = args(name, raw)?;
                Action::PointerScroll { dx, dy }
            }
            "pointer.click" => {
                let Click { button, count } = args(name, raw)?;
                Action::PointerClick { button, count }
            }
            "pointer.down" => Action::PointerDown {
                button: args::<Press>(name, raw)?.button,
            },
            "pointer.up" => Action::PointerUp {
                button: args::<Press>(name, raw)?.button,
            },
            "desktop.next" => Action::DesktopNext,
            "desktop.prev" => Action::DesktopPrev,
            "desktop.overview" => Action::DesktopOverview,
            "desktop.showDesktop" => Action::DesktopShowDesktop,
            "desktop.goto" => Action::DesktopGoto {
                index: args::<Goto>(name, raw)?.index,
            },
            "display.list" => Action::DisplayList,
            "power.wake" => Action::PowerWake,
            "power.screenOff" => Action::PowerScreenOff,
            "power.lock" => Action::PowerLock,
            "power.sleep" => Action::PowerSleep {
                confirm: args::<Confirm>(name, raw)?.confirm,
            },
            "session.forget" => Action::SessionForget,
            _ => {
                return Err((ErrorCode::Unsupported, format!("unknown action `{name}`")));
            }
        };
        action.validate()?;
        Ok(action)
    }

    fn validate(&self) -> Result<(), ParseError> {
        let name = self.name();
        let pointer_ok = |d: f64| d.abs() <= MAX_POINTER_DELTA;
        match self {
            Action::VolumeSet { level } if !(0.0..=1.0).contains(level) => {
                Err(invalid(name, "level must be within 0..=1"))
            }
            Action::VolumeStep { delta } if !(-1.0..=1.0).contains(delta) || *delta == 0.0 => {
                Err(invalid(name, "delta must be within -1..=1 and not 0"))
            }
            Action::MediaSeek { position_ms } if *position_ms > MAX_SEEK_MS => {
                Err(invalid(name, "positionMs is above 24 h"))
            }
            Action::AppActivate { app_id } | Action::AppQuit { app_id }
                if !(1..=MAX_APP_ID_CHARS).contains(&app_id.chars().count()) =>
            {
                Err(invalid(name, "appId must be 1..=512 characters"))
            }
            Action::PointerMove { dx, dy } | Action::PointerScroll { dx, dy }
                if !pointer_ok(*dx) || !pointer_ok(*dy) =>
            {
                Err(invalid(name, "dx and dy must be within ±2000"))
            }
            Action::PointerClick { count, .. } if !(1..=2).contains(count) => {
                Err(invalid(name, "count must be 1 or 2"))
            }
            Action::DesktopGoto { index } if !(1..=16).contains(index) => {
                Err(invalid(name, "index must be within 1..=16"))
            }
            Action::PowerSleep { confirm: false } => Err(invalid(name, "confirm must be true")),
            _ => Ok(()),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Action::VolumeSet { .. } => "volume.set",
            Action::VolumeStep { .. } => "volume.step",
            Action::VolumeMute { .. } => "volume.mute",
            Action::MediaPlayPause => "media.playPause",
            Action::MediaNext => "media.next",
            Action::MediaPrev => "media.prev",
            Action::MediaSeek { .. } => "media.seek",
            Action::AppList => "app.list",
            Action::AppActivate { .. } => "app.activate",
            Action::AppQuit { .. } => "app.quit",
            Action::WindowFullscreen => "window.fullscreen",
            Action::WindowMinimize => "window.minimize",
            Action::WindowNew => "window.new",
            Action::WindowClose => "window.close",
            Action::EditUndo => "edit.undo",
            Action::EditRedo => "edit.redo",
            Action::EditFind => "edit.find",
            Action::EditSave => "edit.save",
            Action::BrowserTabNext => "browser.tabNext",
            Action::BrowserTabPrev => "browser.tabPrev",
            Action::BrowserTabNew => "browser.tabNew",
            Action::BrowserTabClose => "browser.tabClose",
            Action::PointerMove { .. } => "pointer.move",
            Action::PointerScroll { .. } => "pointer.scroll",
            Action::PointerClick { .. } => "pointer.click",
            Action::PointerDown { .. } => "pointer.down",
            Action::PointerUp { .. } => "pointer.up",
            Action::DesktopNext => "desktop.next",
            Action::DesktopPrev => "desktop.prev",
            Action::DesktopOverview => "desktop.overview",
            Action::DesktopShowDesktop => "desktop.showDesktop",
            Action::DesktopGoto { .. } => "desktop.goto",
            Action::DisplayList => "display.list",
            Action::PowerWake => "power.wake",
            Action::PowerScreenOff => "power.screenOff",
            Action::PowerLock => "power.lock",
            Action::PowerSleep { .. } => "power.sleep",
            Action::SessionForget => "session.forget",
        }
    }

    /// Pointer frames stream every 8–16 ms; acking each would flood the link.
    pub fn needs_ack(&self) -> bool {
        !matches!(
            self,
            Action::PointerMove { .. }
                | Action::PointerScroll { .. }
                | Action::PointerClick { .. }
                | Action::PointerDown { .. }
                | Action::PointerUp { .. }
        )
    }

    pub fn is_dangerous(&self) -> bool {
        matches!(
            self,
            Action::PowerSleep { .. }
                | Action::AppQuit { .. }
                | Action::WindowClose
                | Action::SessionForget
        )
    }
}
