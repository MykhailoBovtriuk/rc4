#![allow(non_upper_case_globals, non_snake_case)]

use std::ffi::c_void;

pub type AudioObjectID = u32;
pub type OSStatus = i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AudioObjectPropertyAddress {
    pub selector: u32,
    pub scope: u32,
    pub element: u32,
}

const fn fourcc(s: [u8; 4]) -> u32 {
    u32::from_be_bytes(s)
}

pub const kAudioObjectSystemObject: AudioObjectID = 1;
pub const kAudioHardwarePropertyDefaultOutputDevice: u32 = fourcc(*b"dOut");
pub const kAudioHardwareServiceDeviceProperty_VirtualMainVolume: u32 = fourcc(*b"vmvc");
pub const kAudioDevicePropertyMute: u32 = fourcc(*b"mute");
pub const kAudioObjectPropertyScopeGlobal: u32 = fourcc(*b"glob");
pub const kAudioDevicePropertyScopeOutput: u32 = fourcc(*b"outp");
pub const kAudioObjectPropertyElementMain: u32 = 0;

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    pub fn AudioObjectHasProperty(id: AudioObjectID, addr: *const AudioObjectPropertyAddress)
    -> u8;
    pub fn AudioObjectGetPropertyData(
        id: AudioObjectID,
        addr: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
        data: *mut c_void,
    ) -> OSStatus;
}

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    /// The virtual main volume only exists through `AudioHardwareService`.
    pub fn AudioHardwareServiceSetPropertyData(
        id: AudioObjectID,
        addr: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: u32,
        data: *const c_void,
    ) -> OSStatus;
    pub fn AudioHardwareServiceGetPropertyData(
        id: AudioObjectID,
        addr: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
        data: *mut c_void,
    ) -> OSStatus;
    pub fn AudioHardwareServiceHasProperty(
        id: AudioObjectID,
        addr: *const AudioObjectPropertyAddress,
    ) -> u8;
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    pub fn AXIsProcessTrusted() -> u8;
    pub fn AXIsProcessTrustedWithOptions(options: *const c_void) -> u8;
    pub static kAXTrustedCheckOptionPrompt: *const c_void;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    pub fn IOPMAssertionDeclareUserActivity(
        name: *const c_void,
        user_type: u32,
        assertion_id: *mut u32,
    ) -> i32;
}

pub const kIOPMUserActiveLocal: u32 = 0;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    pub fn CGSessionCopyCurrentDictionary() -> *const c_void;
}

pub const kCFNumberSInt64Type: i32 = 4;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    pub fn CFRelease(cf: *const c_void);
    pub fn CFGetTypeID(cf: *const c_void) -> usize;
    pub fn CFArrayGetTypeID() -> usize;
    pub fn CFStringGetTypeID() -> usize;
    pub fn CFNumberGetTypeID() -> usize;
    pub fn CFArrayGetCount(array: *const c_void) -> isize;
    pub fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
    pub fn CFNumberGetValue(number: *const c_void, kind: i32, value: *mut c_void) -> bool;
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    pub fn AXUIElementCreateApplication(pid: i32) -> *const c_void;
    pub fn AXUIElementCopyAttributeValue(
        element: *const c_void,
        attribute: *const c_void,
        value: *mut *const c_void,
    ) -> i32;
    pub fn AXUIElementSetAttributeValue(
        element: *const c_void,
        attribute: *const c_void,
        value: *const c_void,
    ) -> i32;
    pub fn AXUIElementSetMessagingTimeout(element: *const c_void, seconds: f32) -> i32;
}
