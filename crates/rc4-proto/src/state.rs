use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::language::Language;
use crate::theme::Theme;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "key", content = "value", rename_all = "camelCase")]
pub enum StatePush {
    Volume(VolumeState),
    /// `null` where the built-in screen's brightness cannot be read or set
    /// (no built-in screen, lid closed, or the OS gives no access).
    Brightness(Option<BrightnessState>),
    NowPlaying(NowPlaying),
    Apps(Vec<AppInfo>),
    ActiveApp(ActiveApp),
    Desktop(DesktopState),
    Displays(Vec<DisplayInfo>),
    Power(PowerState),
    Language(Language),
    Theme(Theme),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct VolumeState {
    #[schemars(range(min = 0.0, max = 1.0))]
    pub level: f64,
    pub muted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BrightnessState {
    #[schemars(range(min = 0.0, max = 1.0))]
    pub level: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub art_url: Option<String>,
    pub playing: bool,
    pub position_ms: Option<u64>,
}

/// Decides what the remote's first tab shows for the active app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AppKind {
    Player,
    Browser,
    Generic,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub app_id: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub active: bool,
    pub kind: AppKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActiveApp {
    pub app_id: String,
    pub name: String,
    pub kind: AppKind,
    /// Edit actions whose shortcut the app's own menu has; absent where the OS
    /// cannot read app menus, and then the remote shows them all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<String>>,
}

/// Both fields are null where the OS does not report desktops.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DesktopState {
    pub current: Option<u8>,
    pub total: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PowerState {
    pub locked: bool,
    pub screen_on: bool,
}
