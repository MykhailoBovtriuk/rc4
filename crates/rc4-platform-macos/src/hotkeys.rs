use std::process::Command;

use serde_json::Value;

use crate::chords::{CTRL, Chord, FN, MODIFIER_MASK};

const MOVE_LEFT: &str = "79";
const MOVE_RIGHT: &str = "81";
const FIRST_DESKTOP: u32 = 118;
const ARROW_LEFT: u16 = 123;
const ARROW_RIGHT: u16 = 124;

/// Spaces have no public API; the only way to switch them is the user's own
/// Mission Control shortcuts, so they are read from the system preferences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceHotkeys {
    pub left: Option<Chord>,
    pub right: Option<Chord>,
    pub goto: [Option<Chord>; 16],
}

impl Default for SpaceHotkeys {
    /// What macOS uses when the preferences file has no entry.
    fn default() -> Self {
        Self {
            left: Some(Chord::new(ARROW_LEFT, CTRL | FN)),
            right: Some(Chord::new(ARROW_RIGHT, CTRL | FN)),
            goto: [None; 16],
        }
    }
}

impl SpaceHotkeys {
    /// `root` is `com.apple.symbolichotkeys.plist` converted to JSON.
    pub fn parse(root: &Value) -> Self {
        let mut out = Self::default();
        let Some(keys) = root.get("AppleSymbolicHotKeys") else {
            return out;
        };
        let read = |id: &str, fallback: Option<Chord>| match keys.get(id) {
            Some(entry) => entry_chord(entry),
            None => fallback,
        };
        out.left = read(MOVE_LEFT, out.left);
        out.right = read(MOVE_RIGHT, out.right);
        for (i, slot) in out.goto.iter_mut().enumerate() {
            *slot = read(&(FIRST_DESKTOP + i as u32).to_string(), None);
        }
        out
    }

    pub fn load() -> Self {
        let Some(home) = std::env::var_os("HOME") else {
            return Self::default();
        };
        let path =
            std::path::Path::new(&home).join("Library/Preferences/com.apple.symbolichotkeys.plist");
        let output = Command::new("/usr/bin/plutil")
            .args(["-convert", "json", "-o", "-"])
            .arg(&path)
            .output();
        match output {
            Ok(o) if o.status.success() => {
                serde_json::from_slice(&o.stdout).map_or_default(|v| Self::parse(&v))
            }
            _ => Self::default(),
        }
    }
}

/// Turns on Ctrl+←/→ for «Move left/right a space» when they are off, so
/// switching desktops works without a trip to System Settings. Returns whether
/// anything was changed.
pub fn enable_arrows(current: &SpaceHotkeys) -> bool {
    let missing: Vec<(&str, u16)> = [
        (MOVE_LEFT, ARROW_LEFT, current.left.is_none()),
        (MOVE_RIGHT, ARROW_RIGHT, current.right.is_none()),
    ]
    .into_iter()
    .filter(|(_, _, off)| *off)
    .map(|(id, key, _)| (id, key))
    .collect();
    if missing.is_empty() {
        return false;
    }
    for (id, key) in missing {
        let entry = format!(
            "<dict><key>enabled</key><true/><key>value</key><dict>\
             <key>parameters</key><array><integer>65535</integer>\
             <integer>{key}</integer><integer>{}</integer></array>\
             <key>type</key><string>standard</string></dict></dict>",
            CTRL | FN
        );
        let _ = Command::new("/usr/bin/defaults")
            .args(["write", "com.apple.symbolichotkeys", "AppleSymbolicHotKeys"])
            .args(["-dict-add", id, &entry])
            .status();
    }
    // Without this the WindowServer only picks the new shortcuts up at the next login.
    let _ = Command::new(
        "/System/Library/PrivateFrameworks/SystemAdministration.framework/Resources/activateSettings",
    )
    .arg("-u")
    .status();
    true
}

fn entry_chord(entry: &Value) -> Option<Chord> {
    if !entry.get("enabled")?.as_bool()? {
        return None;
    }
    let params = entry.get("value")?.get("parameters")?.as_array()?;
    let key = u16::try_from(params.get(1)?.as_u64()?).ok()?;
    let flags = params.get(2)?.as_u64()? & MODIFIER_MASK;
    Some(Chord::new(key, flags))
}
