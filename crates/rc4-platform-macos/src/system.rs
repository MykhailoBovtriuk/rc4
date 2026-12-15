use std::process::{Command, Stdio};

use objc2_core_foundation::{CFBoolean, CFDictionary, CFRetained, CFString, CFType};
use objc2_core_graphics::{
    CGDisplayIsAsleep, CGDisplayIsBuiltin, CGGetActiveDisplayList, CGMainDisplayID,
};
use rc4_platform::PlatformError;
use rc4_proto::{DisplayInfo, PowerState};

use crate::ffi;
use crate::nowplaying::run_with_timeout;

// macOS kills Mission Control (SIGKILL) when it is not started through LaunchServices.
const MISSION_CONTROL_ID: &str = "com.apple.exposelauncher";

pub fn displays() -> Vec<DisplayInfo> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    let err = unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &raw mut count) };
    if err.0 != 0 {
        return Vec::new();
    }
    let main = CGMainDisplayID();
    let mut external = 0;
    ids[..count as usize]
        .iter()
        .map(|&id| {
            let name = if CGDisplayIsBuiltin(id) {
                "Built-in display".to_string()
            } else {
                external += 1;
                format!("Display {external}")
            };
            DisplayInfo {
                id: id.to_string(),
                name,
                primary: id == main,
            }
        })
        .collect()
}

pub fn power() -> PowerState {
    PowerState {
        locked: screen_locked(),
        screen_on: !CGDisplayIsAsleep(CGMainDisplayID()),
    }
}

fn screen_locked() -> bool {
    let raw = unsafe { ffi::CGSessionCopyCurrentDictionary() };
    let Some(ptr) = std::ptr::NonNull::new(raw.cast_mut()) else {
        return false;
    };
    let dict: CFRetained<CFDictionary<CFString, CFType>> =
        unsafe { CFRetained::from_raw(ptr.cast()) };
    let key = CFString::from_static_str("CGSSessionScreenIsLocked");
    dict.get(&key)
        .and_then(|v| v.downcast::<CFBoolean>().ok())
        .is_some_and(|b| b.as_bool())
}

pub fn wake() -> Result<(), PlatformError> {
    let name = CFString::from_static_str("rc4 remote wake");
    let mut id = 0u32;
    let code = unsafe {
        ffi::IOPMAssertionDeclareUserActivity(
            CFRetained::as_ptr(&name).as_ptr().cast(),
            ffi::kIOPMUserActiveLocal,
            &raw mut id,
        )
    };
    if code == 0 {
        Ok(())
    } else {
        Err(PlatformError::Internal(format!("wake: IOKit error {code}")))
    }
}

pub fn pmset(arg: &str) -> Result<(), PlatformError> {
    run_with_timeout(Command::new("/usr/bin/pmset").arg(arg))
        .map(|_| ())
        .ok_or_else(|| PlatformError::Internal(format!("pmset {arg} failed")))
}

/// The Mission Control binary takes `1` for «show desktop»; it needs no shortcut.
pub fn mission_control(arg: Option<&str>) -> Result<(), PlatformError> {
    let mut cmd = Command::new("/usr/bin/open");
    cmd.args(["-b", MISSION_CONTROL_ID]);
    if let Some(arg) = arg {
        cmd.args(["--args", arg]);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd
        .spawn()
        .map_err(|e| PlatformError::Internal(format!("Mission Control: {e}")))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}
