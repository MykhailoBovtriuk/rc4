//! Which edit shortcuts the frontmost app's own menu bar has, read through Accessibility.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Mutex;

use objc2_core_foundation::CFString;

use crate::ffi;

const SHIFT: i64 = 1;
const NO_COMMAND: i64 = 8;

/// The action whose chord (see `chords.rs`) is this menu shortcut.
pub fn action_for_shortcut(key: &str, modifiers: i64) -> Option<&'static str> {
    if modifiers & NO_COMMAND != 0 {
        return None;
    }
    match (key.to_ascii_uppercase().as_str(), modifiers) {
        ("Z", 0) => Some("edit.undo"),
        ("Z", SHIFT) => Some("edit.redo"),
        ("F", 0) => Some("edit.find"),
        // VS Code lists Save without its shortcut, yet ⌘S saves there.
        ("S", 0 | SHIFT) => Some("edit.save"),
        _ => None,
    }
}

const ORDER: [&str; 4] = ["edit.undo", "edit.redo", "edit.find", "edit.save"];

struct Ref(*const c_void);

impl Drop for Ref {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { ffi::CFRelease(self.0) }
        }
    }
}

fn attr(element: *const c_void, name: &str) -> Option<Ref> {
    let name = CFString::from_str(name);
    let mut value: *const c_void = std::ptr::null();
    let name_ptr = (&raw const *name).cast::<c_void>();
    let err = unsafe { ffi::AXUIElementCopyAttributeValue(element, name_ptr, &raw mut value) };
    (err == 0 && !value.is_null()).then_some(Ref(value))
}

fn children(element: *const c_void) -> (Option<Ref>, Vec<*const c_void>) {
    let Some(array) = attr(element, "AXChildren") else {
        return (None, Vec::new());
    };
    let items = unsafe {
        if ffi::CFGetTypeID(array.0) != ffi::CFArrayGetTypeID() {
            return (None, Vec::new());
        }
        let n = ffi::CFArrayGetCount(array.0);
        (0..n)
            .map(|i| ffi::CFArrayGetValueAtIndex(array.0, i))
            .collect()
    };
    (Some(array), items)
}

fn string(r: &Ref) -> Option<String> {
    unsafe {
        if ffi::CFGetTypeID(r.0) != ffi::CFStringGetTypeID() {
            return None;
        }
        Some((*r.0.cast::<CFString>()).to_string())
    }
}

fn number(r: &Ref) -> Option<i64> {
    unsafe {
        if ffi::CFGetTypeID(r.0) != ffi::CFNumberGetTypeID() {
            return None;
        }
        let mut v: i64 = 0;
        let ok = ffi::CFNumberGetValue(r.0, ffi::kCFNumberSInt64Type, (&raw mut v).cast());
        ok.then_some(v)
    }
}

fn walk(element: *const c_void, depth: u8, found: &mut Vec<&'static str>) {
    if let Some(key) = attr(element, "AXMenuItemCmdChar").as_ref().and_then(string) {
        let modifiers = attr(element, "AXMenuItemCmdModifiers")
            .as_ref()
            .and_then(number)
            .unwrap_or(0);
        if let Some(action) = action_for_shortcut(&key, modifiers)
            && !found.contains(&action)
        {
            found.push(action);
        }
    }
    if depth == 0 {
        return;
    }
    let (_keep, items) = children(element);
    for item in items {
        walk(item, depth - 1, found);
    }
}

fn read(pid: i32) -> Option<Vec<String>> {
    let app = Ref(unsafe { ffi::AXUIElementCreateApplication(pid) });
    if app.0.is_null() {
        return None;
    }
    unsafe { ffi::AXUIElementSetMessagingTimeout(app.0, 0.5) };
    let bar = attr(app.0, "AXMenuBar")?;
    let mut found = Vec::new();
    // Bar → menu bar item → menu → item → submenu → item (Edit › Find › Find…).
    walk(bar.0, 5, &mut found);
    Some(
        ORDER
            .iter()
            .filter(|a| found.contains(a))
            .map(std::string::ToString::to_string)
            .collect(),
    )
}

static CACHE: Mutex<Option<HashMap<i32, Vec<String>>>> = Mutex::new(None);

/// Read once per process: walking a large menu bar takes a noticeable moment.
/// `None` without Accessibility or when the app has no readable menu bar.
pub fn edit_actions(pid: i32) -> Option<Vec<String>> {
    let mut cache = CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let cache = cache.get_or_insert_with(HashMap::new);
    if let Some(hit) = cache.get(&pid) {
        return Some(hit.clone());
    }
    if !crate::events::accessibility_trusted() {
        return None;
    }
    let actions = read(pid)?;
    if cache.len() > 64 {
        cache.clear();
    }
    cache.insert(pid, actions.clone());
    Some(actions)
}
