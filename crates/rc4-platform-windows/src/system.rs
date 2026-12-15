use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rc4_platform::PlatformError;
use rc4_proto::{DesktopState, DisplayInfo, PowerState};
use windows::Win32::Foundation::{LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
    SelectObject,
};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Power::{
    ES_DISPLAY_REQUIRED, SetSuspendState, SetThreadExecutionState,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::StationsAndDesktops::{
    CloseDesktop, DESKTOP_ACCESS_FLAGS, DESKTOP_CONTROL_FLAGS, OpenInputDesktop, SwitchDesktop,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Shell::SHDefExtractIconW;
use windows::Win32::UI::WindowsAndMessaging::{
    DI_NORMAL, DestroyIcon, DrawIconEx, HICON, HWND_BROADCAST, MONITORINFOF_PRIMARY, PostMessageW,
    SC_MONITORPOWER, WM_SYSCOMMAND,
};
use windows::core::{BOOL, PCWSTR};

use crate::desktops::desktop_state;
use crate::win::{internal, wide};

const DESKTOPS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";
const DESKTOP_SWITCHDESKTOP: u32 = 0x0100;

static SCREEN_OFF: AtomicBool = AtomicBool::new(false);

fn reg_binary(key: &str, value: &str) -> Option<Vec<u8>> {
    let (key, value) = (wide(key), wide(value));
    let mut buf = vec![0u8; 4096];
    let mut len = u32::try_from(buf.len()).ok()?;
    // SAFETY: buf and len describe a writable buffer that outlives the call.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_BINARY,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&raw mut len),
        )
    };
    status.is_ok().then(|| {
        buf.truncate(len as usize);
        buf
    })
}

/// Windows 11 keeps the current desktop next to the list; Windows 10 keeps it
/// per logon session under `SessionInfo\<id>`.
fn current_desktop() -> Option<Vec<u8>> {
    reg_binary(DESKTOPS_KEY, "CurrentVirtualDesktop").or_else(|| {
        let mut session = 0u32;
        // SAFETY: session is a valid out pointer.
        unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &raw mut session) }.ok()?;
        let key = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\SessionInfo\{session}\VirtualDesktops");
        reg_binary(&key, "CurrentVirtualDesktop")
    })
}

pub fn desktops() -> DesktopState {
    let ids = reg_binary(DESKTOPS_KEY, "VirtualDesktopIDs").unwrap_or_default();
    desktop_state(&ids, current_desktop().as_deref())
}

unsafe extern "system" fn collect_monitor(m: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
    // SAFETY: LPARAM is the Vec passed by `displays`, alive during the enumeration.
    unsafe { &mut *(list.0 as *mut Vec<HMONITOR>) }.push(m);
    true.into()
}

pub fn displays() -> Vec<DisplayInfo> {
    let mut monitors: Vec<HMONITOR> = Vec::new();
    // SAFETY: the callback only pushes into `monitors`, which outlives the call.
    let _ = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor),
            LPARAM(&raw mut monitors as isize),
        )
    };
    monitors
        .into_iter()
        .filter_map(|m| {
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = u32::try_from(size_of::<MONITORINFOEXW>()).ok()?;
            // SAFETY: info is a MONITORINFOEXW with its size set, as the API requires.
            unsafe { GetMonitorInfoW(m, (&raw mut info).cast()) }
                .ok()
                .ok()?;
            let end = info
                .szDevice
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(info.szDevice.len());
            let name = String::from_utf16_lossy(&info.szDevice[..end]);
            Some(DisplayInfo {
                id: name.clone(),
                name: name.trim_start_matches(r"\\.\").to_string(),
                primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
            })
        })
        .collect()
}

/// The input desktop cannot be switched to while the lock screen is up.
fn locked() -> bool {
    // SAFETY: the desktop handle is closed right after the check.
    unsafe {
        match OpenInputDesktop(
            DESKTOP_CONTROL_FLAGS(0),
            false,
            DESKTOP_ACCESS_FLAGS(DESKTOP_SWITCHDESKTOP),
        ) {
            Ok(desk) => {
                let unlocked = SwitchDesktop(desk).is_ok();
                let _ = CloseDesktop(desk);
                !unlocked
            }
            Err(_) => true,
        }
    }
}

pub fn power() -> PowerState {
    PowerState {
        locked: locked(),
        screen_on: !SCREEN_OFF.load(Ordering::Relaxed),
    }
}

pub fn wake() -> Result<(), PlatformError> {
    SCREEN_OFF.store(false, Ordering::Relaxed);
    // SAFETY: only sets this thread's execution state flags.
    unsafe { SetThreadExecutionState(ES_DISPLAY_REQUIRED) };
    crate::input::move_by(1.0, 0.0)?;
    crate::input::move_by(-1.0, 0.0)
}

pub fn screen_off() -> Result<(), PlatformError> {
    crate::media::pause_within(Duration::from_millis(500));
    SCREEN_OFF.store(true, Ordering::Relaxed);
    // SAFETY: posting (not sending) to all windows cannot block this thread.
    unsafe {
        PostMessageW(
            Some(HWND_BROADCAST),
            WM_SYSCOMMAND,
            WPARAM(SC_MONITORPOWER as usize),
            LPARAM(2),
        )
    }
    .map_err(internal)
}

pub fn lock() -> Result<(), PlatformError> {
    // SAFETY: no arguments.
    unsafe { LockWorkStation() }.map_err(internal)
}

pub fn sleep() -> Result<(), PlatformError> {
    // SAFETY: no pointers; FALSE, FALSE, FALSE = sleep, allow wake events.
    if unsafe { SetSuspendState(false, false, false) } {
        Ok(())
    } else {
        Err(PlatformError::Internal("sleep was refused".into()))
    }
}

fn version_string(data: &[u8], query: &str) -> Option<String> {
    let query = wide(query);
    let mut ptr: *mut c_void = std::ptr::null_mut();
    let mut len = 0u32;
    // SAFETY: data holds a version resource; VerQueryValueW points into it.
    let found = unsafe {
        VerQueryValueW(
            data.as_ptr().cast(),
            PCWSTR(query.as_ptr()),
            &raw mut ptr,
            &raw mut len,
        )
    };
    if !found.as_bool() || ptr.is_null() || len == 0 {
        return None;
    }
    // SAFETY: ptr points to `len` UTF-16 units (with the terminating zero) inside data.
    let units = unsafe { std::slice::from_raw_parts(ptr.cast::<u16>(), len as usize) };
    let s = String::from_utf16_lossy(units)
        .trim_end_matches('\0')
        .trim()
        .to_string();
    (!s.is_empty()).then_some(s)
}

/// The «File description» from the exe's version info, e.g. «Google Chrome».
pub fn file_description(path: &str) -> Option<String> {
    let path = wide(path);
    // SAFETY: path is a NUL-terminated wide string; the buffer has the size Windows asked for.
    unsafe {
        let size = GetFileVersionInfoSizeW(PCWSTR(path.as_ptr()), None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(PCWSTR(path.as_ptr()), None, size, data.as_mut_ptr().cast()).ok()?;
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let mut len = 0u32;
        let tq = wide(r"\VarFileInfo\Translation");
        let lang = if VerQueryValueW(
            data.as_ptr().cast(),
            PCWSTR(tq.as_ptr()),
            &raw mut ptr,
            &raw mut len,
        )
        .as_bool()
            && len >= 4
        {
            let pair = std::slice::from_raw_parts(ptr.cast::<u16>(), 2);
            format!("{:04x}{:04x}", pair[0], pair[1])
        } else {
            "040904b0".to_string()
        };
        version_string(&data, &format!(r"\StringFileInfo\{lang}\FileDescription"))
    }
}

/// Top-down BGRA pixels of the exe's icon at `size`×`size`.
pub fn exe_icon_pixels(path: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let path = wide(path);
    let mut icon = HICON::default();
    // SAFETY: icon is a valid out pointer; icon_pixels destroys it.
    unsafe { SHDefExtractIconW(PCWSTR(path.as_ptr()), 0, 0, Some(&raw mut icon), None, size) }
        .ok()
        .ok()?;
    if icon.is_invalid() {
        return None;
    }
    icon_pixels(icon, size, true)
}

/// Draws `icon` into a 32-bit DIB; `owned` icons are destroyed afterwards
/// (a window class's shared icon must not be).
pub fn icon_pixels(icon: HICON, size: u32, owned: bool) -> Option<(u32, u32, Vec<u8>)> {
    let side = i32::try_from(size).ok()?;
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).ok()?,
            biWidth: side,
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let byte_len = (size * size * 4) as usize;
    // SAFETY: GDI objects are created, used and released in this block; `bits`
    // points to byte_len bytes owned by the DIB until DeleteObject.
    unsafe {
        let dc = CreateCompatibleDC(None);
        let pixels = match CreateDIBSection(
            Some(dc),
            &raw const info,
            DIB_RGB_COLORS,
            &raw mut bits,
            None,
            0,
        ) {
            Ok(dib) => {
                let old = SelectObject(dc, dib.into());
                let drawn = DrawIconEx(dc, 0, 0, icon, side, side, 0, None, DI_NORMAL).is_ok();
                let pixels = (drawn && !bits.is_null())
                    .then(|| std::slice::from_raw_parts(bits.cast::<u8>(), byte_len).to_vec());
                SelectObject(dc, old);
                let _ = DeleteObject(dib.into());
                pixels
            }
            Err(_) => None,
        };
        let _ = DeleteDC(dc);
        if owned {
            let _ = DestroyIcon(icon);
        }
        pixels.map(|p| (size, size, p))
    }
}
