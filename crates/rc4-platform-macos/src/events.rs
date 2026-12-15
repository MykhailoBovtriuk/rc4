use std::sync::Mutex;

use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFRetained, CFString, CGPoint, CGRect};
use objc2_core_graphics::{
    CGDisplayBounds, CGEvent, CGEventField, CGEventFlags, CGEventTapLocation, CGEventType,
    CGGetActiveDisplayList, CGMouseButton, CGScrollEventUnit,
};
use rc4_platform::PlatformError;
use rc4_proto::Button;

use crate::chords::Chord;
use crate::ffi;

pub fn accessibility_trusted() -> bool {
    unsafe { ffi::AXIsProcessTrusted() != 0 }
}

/// Shows the system dialog that opens Privacy & Security → Accessibility.
pub fn request_accessibility_prompt() -> bool {
    let key: &CFString = unsafe { &*ffi::kAXTrustedCheckOptionPrompt.cast::<CFString>() };
    let options = CFDictionary::from_slices(&[key], &[CFBoolean::new(true)]);
    unsafe { ffi::AXIsProcessTrustedWithOptions(CFRetained::as_ptr(&options).as_ptr().cast()) != 0 }
}

pub fn ensure_trusted() -> Result<(), PlatformError> {
    if accessibility_trusted() {
        Ok(())
    } else {
        Err(PlatformError::Permission("accessibility".into()))
    }
}

fn post<E: std::ops::Deref<Target = CGEvent>>(event: Option<E>) -> Result<(), PlatformError> {
    let event = event.ok_or_else(|| PlatformError::Internal("could not create an event".into()))?;
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    Ok(())
}

pub fn post_chord(chord: Chord) -> Result<(), PlatformError> {
    ensure_trusted()?;
    for down in [true, false] {
        let event = CGEvent::new_keyboard_event(None, chord.key, down);
        if let Some(e) = &event {
            CGEvent::set_flags(Some(e), CGEventFlags(chord.flags));
        }
        post(event)?;
    }
    release_modifiers()
}

/// Flags set on a posted key event stay in the system modifier state after the
/// key goes up, so the next click would arrive as Ctrl- or Cmd-click
/// (Ctrl-click opens the context menu).
fn release_modifiers() -> Result<(), PlatformError> {
    let event = CGEvent::new(None);
    if let Some(e) = &event {
        CGEvent::set_type(Some(e), CGEventType::FlagsChanged);
        CGEvent::set_flags(Some(e), CGEventFlags(0));
    }
    post(event)
}

#[derive(Debug, Clone, Copy)]
pub enum MediaKey {
    PlayPause = 16,
    Next = 17,
    Previous = 18,
}

/// Media keys are not key codes: they are NX system-defined events (subtype 8).
pub fn post_media_key(key: MediaKey) -> Result<(), PlatformError> {
    ensure_trusted()?;
    for (state, flags) in [(0xA, 0xA00), (0xB, 0xB00)] {
        let data1 = ((key as isize) << 16) | (state << 8);
        let event = {
            NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
                NSEventType::SystemDefined,
                objc2_foundation::NSPoint::new(0.0, 0.0),
                NSEventModifierFlags(flags),
                0.0,
                0,
                None,
                8,
                data1,
                -1,
            )
        }
        .ok_or_else(|| PlatformError::Internal("could not create a media key event".into()))?;
        post(event.CGEvent())?;
    }
    Ok(())
}

#[derive(Default)]
pub struct Pointer {
    held: Mutex<Option<Button>>,
}

fn current_location() -> CGPoint {
    let event = CGEvent::new(None);
    CGEvent::location(event.as_deref())
}

fn displays_union() -> Option<CGRect> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    let err = unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &raw mut count) };
    if err.0 != 0 || count == 0 {
        return None;
    }
    let rects: Vec<CGRect> = ids[..count as usize]
        .iter()
        .map(|&id| CGDisplayBounds(id))
        .collect();
    rects.into_iter().reduce(|a, b| {
        let min_x = a.origin.x.min(b.origin.x);
        let min_y = a.origin.y.min(b.origin.y);
        let max_x = (a.origin.x + a.size.width).max(b.origin.x + b.size.width);
        let max_y = (a.origin.y + a.size.height).max(b.origin.y + b.size.height);
        CGRect::new(
            CGPoint::new(min_x, min_y),
            objc2_core_foundation::CGSize::new(max_x - min_x, max_y - min_y),
        )
    })
}

/// Clamped to the bounding box of all displays: gaps between displays of
/// different sizes are left to the window server, which snaps the cursor.
fn clamp(p: CGPoint) -> CGPoint {
    match displays_union() {
        Some(r) => CGPoint::new(
            p.x.clamp(r.origin.x, r.origin.x + r.size.width - 1.0),
            p.y.clamp(r.origin.y, r.origin.y + r.size.height - 1.0),
        ),
        None => p,
    }
}

fn cg_button(b: Button) -> CGMouseButton {
    match b {
        Button::Left => CGMouseButton::Left,
        Button::Right => CGMouseButton::Right,
        Button::Middle => CGMouseButton::Center,
    }
}

fn down_type(b: Button) -> CGEventType {
    match b {
        Button::Left => CGEventType::LeftMouseDown,
        Button::Right => CGEventType::RightMouseDown,
        Button::Middle => CGEventType::OtherMouseDown,
    }
}

fn up_type(b: Button) -> CGEventType {
    match b {
        Button::Left => CGEventType::LeftMouseUp,
        Button::Right => CGEventType::RightMouseUp,
        Button::Middle => CGEventType::OtherMouseUp,
    }
}

fn drag_type(b: Button) -> CGEventType {
    match b {
        Button::Left => CGEventType::LeftMouseDragged,
        Button::Right => CGEventType::RightMouseDragged,
        Button::Middle => CGEventType::OtherMouseDragged,
    }
}

fn mouse(
    kind: CGEventType,
    at: CGPoint,
    button: Button,
    click_state: i64,
) -> Result<(), PlatformError> {
    let event = CGEvent::new_mouse_event(None, kind, at, cg_button(button));
    if let Some(e) = &event {
        CGEvent::set_flags(Some(e), CGEventFlags(0));
        CGEvent::set_integer_value_field(Some(e), CGEventField::MouseEventClickState, click_state);
    }
    post(event)
}

#[allow(
    clippy::unused_self,
    reason = "every pointer action goes through Pointer, even the stateless ones"
)]
impl Pointer {
    pub fn move_by(&self, dx: f64, dy: f64) -> Result<(), PlatformError> {
        ensure_trusted()?;
        let here = current_location();
        let to = clamp(CGPoint::new(here.x + dx, here.y + dy));
        let held = *self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match held {
            Some(b) => mouse(drag_type(b), to, b, 1),
            None => mouse(CGEventType::MouseMoved, to, Button::Left, 0),
        }
    }

    pub fn scroll(&self, dx: f64, dy: f64) -> Result<(), PlatformError> {
        ensure_trusted()?;
        let event = CGEvent::new_scroll_wheel_event2(
            None,
            CGScrollEventUnit::Pixel,
            2,
            dy.round() as i32,
            dx.round() as i32,
            0,
        );
        post(event)
    }

    pub fn click(&self, button: Button, count: u8) -> Result<(), PlatformError> {
        ensure_trusted()?;
        let at = current_location();
        for n in 1..=i64::from(count) {
            mouse(down_type(button), at, button, n)?;
            mouse(up_type(button), at, button, n)?;
        }
        Ok(())
    }

    pub fn down(&self, button: Button) -> Result<(), PlatformError> {
        ensure_trusted()?;
        *self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(button);
        mouse(down_type(button), current_location(), button, 1)
    }

    pub fn up(&self, button: Button) -> Result<(), PlatformError> {
        ensure_trusted()?;
        *self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        mouse(up_type(button), current_location(), button, 1)
    }
}
