//! Reading and writing Accessibility attributes of other apps' elements.

use std::ffi::c_void;

use objc2_core_foundation::{CFBoolean, CFString};

use crate::ffi;

const MESSAGING_TIMEOUT_S: f32 = 0.5;

/// An owned Core Foundation object.
pub struct Ref(pub *const c_void);

impl Drop for Ref {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { ffi::CFRelease(self.0) }
        }
    }
}

pub fn app_element(pid: i32) -> Option<Ref> {
    let app = Ref(unsafe { ffi::AXUIElementCreateApplication(pid) });
    if app.0.is_null() {
        return None;
    }
    unsafe { ffi::AXUIElementSetMessagingTimeout(app.0, MESSAGING_TIMEOUT_S) };
    Some(app)
}

pub fn attr(element: *const c_void, name: &str) -> Option<Ref> {
    let name = CFString::from_str(name);
    let mut value: *const c_void = std::ptr::null();
    let name_ptr = (&raw const *name).cast::<c_void>();
    let err = unsafe { ffi::AXUIElementCopyAttributeValue(element, name_ptr, &raw mut value) };
    (err == 0 && !value.is_null()).then_some(Ref(value))
}

/// False also when the element has no such attribute.
pub fn flag(element: *const c_void, name: &str) -> bool {
    let yes: *const CFBoolean = CFBoolean::new(true);
    attr(element, name).is_some_and(|v| v.0 == yes.cast::<c_void>())
}

/// A refusal is not reported: callers read the flag back.
pub fn set_flag(element: *const c_void, name: &str, value: bool) {
    let name = CFString::from_str(name);
    let name_ptr = (&raw const *name).cast::<c_void>();
    let value: *const CFBoolean = CFBoolean::new(value);
    unsafe { ffi::AXUIElementSetAttributeValue(element, name_ptr, value.cast::<c_void>()) };
}
