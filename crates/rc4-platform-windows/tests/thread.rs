//! The desktop app builds the adapter on its UI thread, where the windowing library needs a
//! single-threaded COM apartment (OLE, for drag and drop). Claiming that thread as
//! multithreaded made the first window panic with `RPC_E_CHANGED_MODE`.
#![cfg(windows)]

use rc4_platform_windows::WindowsPlatform;
use windows::Win32::System::Ole::OleInitialize;

#[test]
fn new_leaves_the_calling_thread_free_for_the_ui() {
    let _platform = WindowsPlatform::new();
    // SAFETY: no reserved pointer; this test thread owns its own apartment.
    let ole = unsafe { OleInitialize(None) };
    assert!(
        ole.is_ok(),
        "the UI thread is no longer usable for OLE: {ole:?}"
    );
}
