use rc4_proto::AppKind;

pub const MUSIC: &str = "com.apple.Music";
pub const SPOTIFY: &str = "com.spotify.client";

const PLAYERS: &[&str] = &[MUSIC, SPOTIFY];
const BROWSERS: &[&str] = &[
    "com.apple.Safari",
    "com.google.Chrome",
    "org.mozilla.firefox",
    "com.microsoft.edgemac",
    "com.brave.Browser",
    "company.thebrowser.Browser",
];

pub fn app_kind(bundle_id: &str) -> AppKind {
    if PLAYERS.contains(&bundle_id) {
        AppKind::Player
    } else if BROWSERS.contains(&bundle_id) {
        AppKind::Browser
    } else {
        AppKind::Generic
    }
}
