//! Brightness of the built-in screen through the private `DisplayServices`
//! framework, the one the brightness keys and Control Centre use. It is loaded
//! at run time, so a macOS without it only loses the slider.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::OnceLock;

use objc2_core_graphics::{CGDisplayIsBuiltin, CGGetActiveDisplayList};
use rc4_platform::PlatformError;
use rc4_proto::BrightnessState;

const FRAMEWORK: &CStr =
    c"/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices";
const RTLD_LAZY: c_int = 0x1;

type GetFn = unsafe extern "C" fn(u32, *mut f32) -> c_int;
type SetFn = unsafe extern "C" fn(u32, f32) -> c_int;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

struct Api {
    get: GetFn,
    set: SetFn,
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        let handle = unsafe { dlopen(FRAMEWORK.as_ptr(), RTLD_LAZY) };
        if handle.is_null() {
            return None;
        }
        let get = unsafe { dlsym(handle, c"DisplayServicesGetBrightness".as_ptr()) };
        let set = unsafe { dlsym(handle, c"DisplayServicesSetBrightness".as_ptr()) };
        if get.is_null() || set.is_null() {
            return None;
        }
        // SAFETY: both symbols have these C signatures in every macOS that ships them.
        Some(unsafe {
            Api {
                get: std::mem::transmute::<*mut c_void, GetFn>(get),
                set: std::mem::transmute::<*mut c_void, SetFn>(set),
            }
        })
    })
    .as_ref()
}

/// Absent while the lid is closed: the built-in screen is then not active.
fn builtin_display() -> Option<u32> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    let err = unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &raw mut count) };
    if err.0 != 0 {
        return None;
    }
    ids[..count as usize]
        .iter()
        .copied()
        .find(|&id| CGDisplayIsBuiltin(id))
}

fn to_level(raw: f32) -> f64 {
    (f64::from(raw).clamp(0.0, 1.0) * 1000.0).round() / 1000.0
}

/// `None` where there is no open built-in screen or no way to read it.
pub fn get() -> Option<BrightnessState> {
    let api = api()?;
    let display = builtin_display()?;
    let mut raw = 0.0f32;
    let code = unsafe { (api.get)(display, &raw mut raw) };
    (code == 0).then(|| BrightnessState {
        level: to_level(raw),
    })
}

pub fn set(level: f64) -> Result<(), PlatformError> {
    let api = api().ok_or(PlatformError::Unsupported)?;
    let display = builtin_display().ok_or(PlatformError::Unsupported)?;
    let code = unsafe { (api.set)(display, level.clamp(0.0, 1.0) as f32) };
    if code == 0 {
        Ok(())
    } else {
        Err(PlatformError::Internal(format!(
            "set brightness: DisplayServices error {code}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::to_level;

    #[test]
    fn levels_are_clamped_and_rounded() {
        assert!((to_level(0.123_456) - 0.123).abs() < f64::EPSILON);
        assert!((to_level(-0.5) - 0.0).abs() < f64::EPSILON);
        assert!((to_level(1.5) - 1.0).abs() < f64::EPSILON);
    }
}
