//! The light or dark look chosen in System Settings.

use objc2_foundation::{NSUserDefaults, ns_string};

/// Reads the system-wide setting, not this app's own look, which rc4 may have overridden.
/// The key exists only while the system is dark, also when «Auto» made it so.
pub fn system_is_dark() -> bool {
    NSUserDefaults::standardUserDefaults()
        .stringForKey(ns_string!("AppleInterfaceStyle"))
        .is_some_and(|style| style.to_string() == "Dark")
}
