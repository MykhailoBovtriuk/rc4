use std::fmt::Display;

use rc4_platform::PlatformError;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::{PWSTR, s, w};

pub fn internal(e: impl Display) -> PlatformError {
    PlatformError::Internal(e.to_string())
}

/// COM must be initialised on every thread that touches Core Audio or `WinRT`;
/// a second call on the same thread is harmless.
pub fn com_init() {
    // SAFETY: no reserved pointer; the result only says whether COM was already up.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle came from OpenProcess / OpenProcessToken and is closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn open_process(pid: u32) -> Option<Handle> {
    // SAFETY: plain query access to another process; failure is returned, not UB.
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
        .ok()
        .map(Handle)
}

pub fn exe_path(pid: u32) -> Option<String> {
    let process = open_process(pid)?;
    let mut buf = [0u16; 1024];
    let mut len = u32::try_from(buf.len()).ok()?;
    // SAFETY: buf outlives the call and len holds its size in u16 units.
    unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &raw mut len,
        )
    }
    .ok()?;
    Some(String::from_utf16_lossy(&buf[..len as usize]))
}

pub fn window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    // SAFETY: pid is a valid out pointer for the duration of the call.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    pid
}

fn token_elevated(process: HANDLE) -> Option<bool> {
    let mut token = HANDLE::default();
    // SAFETY: token is a valid out pointer; the opened token is closed by Handle.
    unsafe { OpenProcessToken(process, TOKEN_QUERY, &raw mut token) }.ok()?;
    let token = Handle(token);
    let mut elevation = TOKEN_ELEVATION::default();
    let mut len = 0u32;
    let size = u32::try_from(size_of::<TOKEN_ELEVATION>()).ok()?;
    // SAFETY: the buffer is a TOKEN_ELEVATION of exactly `size` bytes.
    unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size,
            &raw mut len,
        )
    }
    .ok()?;
    Some(elevation.TokenIsElevated != 0)
}

/// Windows drops input sent to an elevated window from a normal process
/// (UIPI) without any error, so this is checked before every input action.
pub fn ensure_input_allowed() -> Result<(), PlatformError> {
    // SAFETY: the pseudo handle of the current process needs no closing.
    if token_elevated(unsafe { GetCurrentProcess() }) == Some(true) {
        return Ok(());
    }
    // SAFETY: no arguments; may return a null window.
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() {
        return Ok(());
    }
    let elevated =
        open_process(window_pid(hwnd)).is_some_and(|p| token_elevated(p.0) != Some(false));
    if elevated {
        Err(PlatformError::Permission("elevated".into()))
    } else {
        Ok(())
    }
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Pointer and screen coordinates must be physical pixels on every monitor.
/// `SetProcessDpiAwarenessContext` only exists since Windows 10 1703, and a
/// static import of a missing function stops the exe from starting at all,
/// so it is looked up at run time with the Vista-era call as the fallback.
pub fn make_dpi_aware() {
    type SetContext = unsafe extern "system" fn(isize) -> i32;
    type SetAware = unsafe extern "system" fn() -> i32;
    const PER_MONITOR_AWARE_V2: isize = -4;
    // SAFETY: user32 is always loaded in a GUI-capable process; the looked-up
    // pointers are cast to the documented signatures of these two functions.
    unsafe {
        let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else {
            return;
        };
        if let Some(f) = GetProcAddress(user32, s!("SetProcessDpiAwarenessContext")) {
            let set: SetContext = std::mem::transmute(f);
            if set(PER_MONITOR_AWARE_V2) != 0 {
                return;
            }
        }
        if let Some(f) = GetProcAddress(user32, s!("SetProcessDPIAware")) {
            let set: SetAware = std::mem::transmute(f);
            set();
        }
    }
}
