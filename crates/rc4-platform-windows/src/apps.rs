use std::collections::HashMap;
use std::sync::Mutex;

use rc4_platform::PlatformError;
use rc4_proto::{ActiveApp, AppInfo};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GCLP_HICON, GW_OWNER, GWL_EXSTYLE, GetClassNameW,
    GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowTextLengthW, HICON, IsIconic,
    IsWindowVisible, PostMessageW, SW_MINIMIZE, SW_RESTORE, SetForegroundWindow, ShowWindow,
    WM_CLOSE, WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

use crate::chords::vk;
use crate::kind::{app_id_from_path, app_kind};
use crate::win::{exe_path, window_pid};
use crate::{icon, input};

/// UWP apps (Settings, Calculator, Media Player) live in a frame window owned
/// by this host; the real app is the process of one of its child windows.
const UWP_HOST: &str = "applicationframehost.exe";

/// Visible, titled windows of the shell itself that are not apps.
const SHELL_CLASSES: &[&str] = &[
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

pub struct Window {
    pub hwnd: HWND,
    pub app_id: String,
    pub path: String,
}

unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> BOOL {
    // SAFETY: LPARAM is the Vec passed by `top_windows`, alive during EnumWindows.
    let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
    list.push(hwnd);
    true.into()
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    // SAFETY: buf is a writable buffer of the length passed.
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..usize::try_from(len).unwrap_or(0)])
}

fn is_app_window(hwnd: HWND) -> bool {
    if SHELL_CLASSES.contains(&class_name(hwnd).as_str()) {
        return false;
    }
    let mut cloaked = 0u32;
    // SAFETY: read-only queries on a window handle; cloaked is a u32 out buffer.
    unsafe {
        let tool = GetWindowLongW(hwnd, GWL_EXSTYLE).cast_unsigned() & WS_EX_TOOLWINDOW.0 != 0;
        let owned = GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid());
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            u32::try_from(size_of::<u32>()).unwrap_or(4),
        );
        IsWindowVisible(hwnd).as_bool()
            && !tool
            && !owned
            && cloaked == 0
            && GetWindowTextLengthW(hwnd) > 0
    }
}

fn top_windows() -> Vec<HWND> {
    let mut list: Vec<HWND> = Vec::new();
    // SAFETY: the callback only pushes into `list`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut list as isize)) };
    list
}

fn real_pid(hwnd: HWND, host_pid: u32) -> u32 {
    let mut children: Vec<HWND> = Vec::new();
    // SAFETY: as in top_windows.
    let _ = unsafe {
        EnumChildWindows(
            Some(hwnd),
            Some(collect),
            LPARAM(&raw mut children as isize),
        )
    };
    children
        .into_iter()
        .map(window_pid)
        .find(|&pid| pid != host_pid)
        .unwrap_or(host_pid)
}

fn describe(hwnd: HWND) -> Option<Window> {
    let mut pid = window_pid(hwnd);
    let mut path = exe_path(pid)?;
    if app_id_from_path(&path) == UWP_HOST {
        pid = real_pid(hwnd, pid);
        path = exe_path(pid)?;
    }
    Some(Window {
        hwnd,
        app_id: app_id_from_path(&path),
        path,
    })
}

/// Top-level app windows, front to back.
pub fn windows() -> Vec<Window> {
    top_windows()
        .into_iter()
        .filter(|&h| is_app_window(h))
        .filter_map(describe)
        .filter(|w| w.app_id != UWP_HOST)
        .collect()
}

pub fn display_name(path: &str, app_id: &str) -> String {
    crate::system::file_description(path).unwrap_or_else(|| {
        let stem = app_id.strip_suffix(".exe").unwrap_or(app_id);
        let mut chars = stem.chars();
        chars
            .next()
            .map_or_default(|c| c.to_uppercase().chain(chars).collect())
    })
}

pub fn icon_url(app_id: &str) -> String {
    format!("/icons/{app_id}.png")
}

#[derive(Default)]
pub struct Apps {
    paths: Mutex<HashMap<String, (String, isize)>>,
    names: Mutex<HashMap<String, String>>,
}

impl Apps {
    fn name(&self, w: &Window) -> String {
        let mut names = self
            .names
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        names
            .entry(w.path.clone())
            .or_insert_with(|| display_name(&w.path, &w.app_id))
            .clone()
    }

    pub fn list(&self) -> Vec<AppInfo> {
        let active = frontmost_window().map(|w| w.app_id);
        let mut out: Vec<AppInfo> = Vec::new();
        let mut paths = HashMap::new();
        for w in windows() {
            if out.iter().any(|a| a.app_id == w.app_id) {
                continue;
            }
            out.push(AppInfo {
                name: self.name(&w),
                icon_url: Some(icon_url(&w.app_id)),
                active: active.as_deref() == Some(w.app_id.as_str()),
                kind: app_kind(&w.app_id),
                app_id: w.app_id.clone(),
            });
            paths.insert(w.app_id, (w.path, w.hwnd.0 as isize));
        }
        *self
            .paths
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = paths;
        out
    }

    pub fn frontmost(&self) -> Option<ActiveApp> {
        let w = frontmost_window()?;
        Some(ActiveApp {
            name: self.name(&w),
            kind: app_kind(&w.app_id),
            app_id: w.app_id,
            actions: None,
        })
    }

    pub fn icon_png(&self, app_id: &str) -> Option<Vec<u8>> {
        let (path, hwnd) = self
            .paths
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(app_id)
            .cloned()?;
        let (w, h, bgra) =
            crate::system::exe_icon_pixels(&path, icon::ICON_SIZE).or_else(|| {
                crate::system::icon_pixels(
                    class_icon(HWND(hwnd as *mut _))?,
                    icon::ICON_SIZE,
                    false,
                )
            })?;
        icon::bgra_to_png(w, h, &bgra)
    }
}

fn frontmost_window() -> Option<Window> {
    // SAFETY: no arguments; a null window is filtered out.
    let hwnd = unsafe { GetForegroundWindow() };
    (!hwnd.is_invalid()).then(|| describe(hwnd)).flatten()
}

fn not_running(app_id: &str) -> PlatformError {
    PlatformError::Internal(format!("app `{app_id}` is not running"))
}

/// Windows only lets the app that received the last input take the
/// foreground; a synthetic Alt press makes this process that app.
pub fn activate(app_id: &str) -> Result<(), PlatformError> {
    let w = windows()
        .into_iter()
        .find(|w| w.app_id == app_id)
        .ok_or_else(|| not_running(app_id))?;
    // SAFETY: plain window calls on a handle that EnumWindows just returned.
    unsafe {
        if IsIconic(w.hwnd).as_bool() {
            let _ = ShowWindow(w.hwnd, SW_RESTORE);
        }
        let _ = input::tap_key(vk::MENU);
        if SetForegroundWindow(w.hwnd).as_bool() {
            Ok(())
        } else {
            Err(PlatformError::Internal(
                "Windows refused to bring the app forward".into(),
            ))
        }
    }
}

pub fn quit(app_id: &str) -> Result<(), PlatformError> {
    let targets: Vec<Window> = windows()
        .into_iter()
        .filter(|w| w.app_id == app_id)
        .collect();
    if targets.is_empty() {
        return Err(not_running(app_id));
    }
    for w in targets {
        // SAFETY: posting a message to a window handle; failure means it already closed.
        let _ = unsafe { PostMessageW(Some(w.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
    Ok(())
}

pub fn minimize_front() -> Result<(), PlatformError> {
    let w = frontmost_window().ok_or(PlatformError::Unsupported)?;
    // SAFETY: as above.
    let _ = unsafe { ShowWindow(w.hwnd, SW_MINIMIZE) };
    Ok(())
}

/// Store apps keep their icons outside the exe; their window class still has one.
fn class_icon(hwnd: HWND) -> Option<HICON> {
    // 32-bit user32.dll has no GetClassLongPtrW.
    #[cfg(target_pointer_width = "64")]
    use windows::Win32::UI::WindowsAndMessaging::GetClassLongPtrW as class_long;
    #[cfg(target_pointer_width = "32")]
    use windows::Win32::UI::WindowsAndMessaging::GetClassLongW as class_long;

    // SAFETY: reads a class field of a window that may have closed; 0 means none.
    let raw = unsafe { class_long(hwnd, GCLP_HICON) };
    (raw != 0).then_some(HICON(raw as *mut _))
}
