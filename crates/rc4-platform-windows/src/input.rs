use std::sync::Mutex;

use rc4_platform::PlatformError;
use rc4_proto::Button;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE,
    MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN,
};

use crate::chords::{Chord, vk};
use crate::win::ensure_input_allowed;

/// Wheel units per phone pixel: one notch (120) for 40 px of finger travel.
const WHEEL_PER_PIXEL: f64 = 3.0;

fn is_extended(key: u16) -> bool {
    matches!(
        key,
        vk::LEFT | vk::RIGHT | vk::LWIN | 0x21..=0x28 | 0x2D | 0x2E
    )
}

fn key(code: u16, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    if is_extended(code) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(code),
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                #[allow(
                    clippy::cast_sign_loss,
                    reason = "wheel data is a signed value in a u32 field"
                )]
                mouseData: data as u32,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send(inputs: &[INPUT]) -> Result<(), PlatformError> {
    let size = i32::try_from(size_of::<INPUT>()).expect("INPUT size fits i32");
    // SAFETY: the slice is valid for the call and size is the size of one INPUT.
    let sent = unsafe { SendInput(inputs, size) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        Err(PlatformError::Permission("elevated".into()))
    }
}

pub fn tap_key(code: u16) -> Result<(), PlatformError> {
    send(&[key(code, false), key(code, true)])
}

pub fn post_chord(chord: Chord) -> Result<(), PlatformError> {
    ensure_input_allowed()?;
    let mods = chord.modifier_keys();
    let mut inputs: Vec<INPUT> = mods.iter().map(|&m| key(m, false)).collect();
    inputs.push(key(chord.key, false));
    inputs.push(key(chord.key, true));
    inputs.extend(mods.iter().rev().map(|&m| key(m, true)));
    send(&inputs)
}

pub fn media_key(code: u16) -> Result<(), PlatformError> {
    tap_key(code)
}

fn button_flags(b: Button) -> (MOUSE_EVENT_FLAGS, MOUSE_EVENT_FLAGS) {
    match b {
        Button::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        Button::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        Button::Middle => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
    }
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    // SAFETY: p is a valid out pointer.
    let _ = unsafe { GetCursorPos(&raw mut p) };
    p
}

/// Absolute coordinates over all monitors avoid Windows pointer acceleration,
/// which would scale relative moves unpredictably.
#[allow(
    clippy::cast_possible_truncation,
    reason = "screen coordinates fit i32"
)]
fn absolute_move(x: f64, y: f64) -> INPUT {
    // SAFETY: GetSystemMetrics only reads system values.
    let (vx, vy, vw, vh) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(2),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(2),
        )
    };
    let x = x.clamp(f64::from(vx), f64::from(vx + vw - 1));
    let y = y.clamp(f64::from(vy), f64::from(vy + vh - 1));
    let nx = ((x - f64::from(vx)) * 65535.0 / f64::from(vw - 1)).round() as i32;
    let ny = ((y - f64::from(vy)) * 65535.0 / f64::from(vh - 1)).round() as i32;
    mouse(
        MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
        nx,
        ny,
        0,
    )
}

#[derive(Default)]
pub struct Pointer {
    scroll_rest: Mutex<(f64, f64)>,
}

impl Pointer {
    pub fn move_by(&self, dx: f64, dy: f64) -> Result<(), PlatformError> {
        ensure_input_allowed()?;
        let at = cursor();
        send(&[absolute_move(f64::from(at.x) + dx, f64::from(at.y) + dy)])
    }

    #[allow(clippy::cast_possible_truncation, reason = "wheel steps are small")]
    pub fn scroll(&self, dx: f64, dy: f64) -> Result<(), PlatformError> {
        ensure_input_allowed()?;
        let mut rest = self
            .scroll_rest
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let wy = dy * WHEEL_PER_PIXEL + rest.1;
        let wx = -dx * WHEEL_PER_PIXEL + rest.0;
        *rest = (wx.fract(), wy.fract());
        let mut inputs = Vec::new();
        if wy.trunc() != 0.0 {
            inputs.push(mouse(MOUSEEVENTF_WHEEL, 0, 0, wy.trunc() as i32));
        }
        if wx.trunc() != 0.0 {
            inputs.push(mouse(MOUSEEVENTF_HWHEEL, 0, 0, wx.trunc() as i32));
        }
        if inputs.is_empty() {
            Ok(())
        } else {
            send(&inputs)
        }
    }

    pub fn click(&self, button: Button, count: u8) -> Result<(), PlatformError> {
        ensure_input_allowed()?;
        let (down, up) = button_flags(button);
        let inputs: Vec<INPUT> = (0..count)
            .flat_map(|_| [mouse(down, 0, 0, 0), mouse(up, 0, 0, 0)])
            .collect();
        send(&inputs)
    }

    pub fn down(&self, button: Button) -> Result<(), PlatformError> {
        ensure_input_allowed()?;
        send(&[mouse(button_flags(button).0, 0, 0, 0)])
    }

    pub fn up(&self, button: Button) -> Result<(), PlatformError> {
        ensure_input_allowed()?;
        send(&[mouse(button_flags(button).1, 0, 0, 0)])
    }
}
