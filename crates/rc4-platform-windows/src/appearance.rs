//! The light or dark look chosen in Windows Settings.

use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::w;

/// Windows without the setting is light.
pub fn system_is_dark() -> bool {
    let mut light = 1u32;
    let mut len = u32::BITS / 8;
    // SAFETY: light and len describe a writable DWORD that outlives the call.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&raw mut len),
        )
    };
    status.is_ok() && light == 0
}
