use rc4_proto::AppKind;

const PLAYERS: &[&str] = &["spotify.exe", "music.ui.exe", "vlc.exe", "foobar2000.exe"];
const BROWSERS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "arc.exe",
];

/// `appId` of a process: its exe file name in lower case, e.g. `chrome.exe`.
pub fn app_id_from_path(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

pub fn app_kind(app_id: &str) -> AppKind {
    if PLAYERS.contains(&app_id) {
        AppKind::Player
    } else if BROWSERS.contains(&app_id) {
        AppKind::Browser
    } else {
        AppKind::Generic
    }
}
