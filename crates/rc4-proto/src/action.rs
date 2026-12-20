use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod parse;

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
    /// Brightness of the built-in screen.
    #[serde(rename = "brightness.set")]
    BrightnessSet {
        #[schemars(range(min = 0.0, max = 1.0))]
        level: f64,
    },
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
    "brightness.set",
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

impl Action {
    pub fn name(&self) -> &'static str {
        match self {
            Self::VolumeSet { .. } => "volume.set",
            Self::VolumeStep { .. } => "volume.step",
            Self::VolumeMute { .. } => "volume.mute",
            Self::BrightnessSet { .. } => "brightness.set",
            Self::MediaPlayPause => "media.playPause",
            Self::MediaNext => "media.next",
            Self::MediaPrev => "media.prev",
            Self::MediaSeek { .. } => "media.seek",
            Self::AppList => "app.list",
            Self::AppActivate { .. } => "app.activate",
            Self::AppQuit { .. } => "app.quit",
            Self::WindowFullscreen => "window.fullscreen",
            Self::WindowMinimize => "window.minimize",
            Self::WindowNew => "window.new",
            Self::WindowClose => "window.close",
            Self::EditUndo => "edit.undo",
            Self::EditRedo => "edit.redo",
            Self::EditFind => "edit.find",
            Self::EditSave => "edit.save",
            Self::BrowserTabNext => "browser.tabNext",
            Self::BrowserTabPrev => "browser.tabPrev",
            Self::BrowserTabNew => "browser.tabNew",
            Self::BrowserTabClose => "browser.tabClose",
            Self::PointerMove { .. } => "pointer.move",
            Self::PointerScroll { .. } => "pointer.scroll",
            Self::PointerClick { .. } => "pointer.click",
            Self::PointerDown { .. } => "pointer.down",
            Self::PointerUp { .. } => "pointer.up",
            Self::DesktopNext => "desktop.next",
            Self::DesktopPrev => "desktop.prev",
            Self::DesktopOverview => "desktop.overview",
            Self::DesktopShowDesktop => "desktop.showDesktop",
            Self::DesktopGoto { .. } => "desktop.goto",
            Self::DisplayList => "display.list",
            Self::PowerWake => "power.wake",
            Self::PowerScreenOff => "power.screenOff",
            Self::PowerLock => "power.lock",
            Self::PowerSleep { .. } => "power.sleep",
            Self::SessionForget => "session.forget",
        }
    }

    /// Pointer frames stream every 8–16 ms; acking each would flood the link.
    pub fn needs_ack(&self) -> bool {
        !matches!(
            self,
            Self::PointerMove { .. }
                | Self::PointerScroll { .. }
                | Self::PointerClick { .. }
                | Self::PointerDown { .. }
                | Self::PointerUp { .. }
        )
    }

    pub fn is_dangerous(&self) -> bool {
        matches!(
            self,
            Self::PowerSleep { .. }
                | Self::AppQuit { .. }
                | Self::WindowClose
                | Self::SessionForget
        )
    }
}
