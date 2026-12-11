use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

use rc4_platform::PlatformError;
use rc4_proto::VolumeState;

use crate::ffi::{
    AudioHardwareServiceGetPropertyData, AudioHardwareServiceHasProperty,
    AudioHardwareServiceSetPropertyData, AudioObjectGetPropertyData, AudioObjectHasProperty,
    AudioObjectID, AudioObjectPropertyAddress, OSStatus, kAudioDevicePropertyMute,
    kAudioDevicePropertyScopeOutput, kAudioHardwarePropertyDefaultOutputDevice,
    kAudioHardwareServiceDeviceProperty_VirtualMainVolume, kAudioObjectPropertyElementMain,
    kAudioObjectPropertyScopeGlobal, kAudioObjectSystemObject,
};

fn address(selector: u32, scope: u32) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        selector,
        scope,
        element: kAudioObjectPropertyElementMain,
    }
}

fn status(code: OSStatus, what: &str) -> Result<(), PlatformError> {
    if code == 0 {
        Ok(())
    } else {
        Err(PlatformError::Internal(format!(
            "{what}: CoreAudio error {code}"
        )))
    }
}

pub fn default_output() -> Result<AudioObjectID, PlatformError> {
    let addr = address(
        kAudioHardwarePropertyDefaultOutputDevice,
        kAudioObjectPropertyScopeGlobal,
    );
    let mut id: AudioObjectID = 0;
    let mut size = size_of::<AudioObjectID>() as u32;
    let code = unsafe {
        AudioObjectGetPropertyData(
            kAudioObjectSystemObject,
            &raw const addr,
            0,
            ptr::null(),
            &raw mut size,
            (&raw mut id).cast::<c_void>(),
        )
    };
    status(code, "default output device")?;
    if id == 0 {
        return Err(PlatformError::Unsupported);
    }
    Ok(id)
}

const VOLUME: AudioObjectPropertyAddress = AudioObjectPropertyAddress {
    selector: kAudioHardwareServiceDeviceProperty_VirtualMainVolume,
    scope: kAudioDevicePropertyScopeOutput,
    element: kAudioObjectPropertyElementMain,
};

const MUTE: AudioObjectPropertyAddress = AudioObjectPropertyAddress {
    selector: kAudioDevicePropertyMute,
    scope: kAudioDevicePropertyScopeOutput,
    element: kAudioObjectPropertyElementMain,
};

pub fn get() -> Result<VolumeState, PlatformError> {
    let device = default_output()?;
    if unsafe { AudioHardwareServiceHasProperty(device, &VOLUME) } == 0 {
        return Err(PlatformError::Unsupported);
    }
    let mut level: f32 = 0.0;
    let mut size = size_of::<f32>() as u32;
    let code = unsafe {
        AudioHardwareServiceGetPropertyData(
            device,
            &VOLUME,
            0,
            ptr::null(),
            &raw mut size,
            (&raw mut level).cast::<c_void>(),
        )
    };
    status(code, "read volume")?;
    let mut muted: u32 = 0;
    let mut size = size_of::<u32>() as u32;
    let has_mute = unsafe { AudioObjectHasProperty(device, &MUTE) } != 0;
    if has_mute {
        let code = unsafe {
            AudioObjectGetPropertyData(
                device,
                &MUTE,
                0,
                ptr::null(),
                &raw mut size,
                (&raw mut muted).cast::<c_void>(),
            )
        };
        status(code, "read mute")?;
    }
    Ok(VolumeState {
        level: (f64::from(level).clamp(0.0, 1.0) * 1000.0).round() / 1000.0,
        muted: muted != 0,
    })
}

pub fn set_level(level: f64) -> Result<(), PlatformError> {
    let device = default_output()?;
    if unsafe { AudioHardwareServiceHasProperty(device, &VOLUME) } == 0 {
        return Err(PlatformError::Unsupported);
    }
    let value = level.clamp(0.0, 1.0) as f32;
    let code = unsafe {
        AudioHardwareServiceSetPropertyData(
            device,
            &VOLUME,
            0,
            ptr::null(),
            size_of::<f32>() as u32,
            (&raw const value).cast::<c_void>(),
        )
    };
    status(code, "set volume")?;
    if value > 0.0 && get()?.muted {
        set_muted(false)?;
    }
    Ok(())
}

pub fn set_muted(muted: bool) -> Result<(), PlatformError> {
    let device = default_output()?;
    if unsafe { AudioObjectHasProperty(device, &MUTE) } == 0 {
        return Err(PlatformError::Unsupported);
    }
    let value = u32::from(muted);
    let code = unsafe {
        AudioHardwareServiceSetPropertyData(
            device,
            &MUTE,
            0,
            ptr::null(),
            size_of::<u32>() as u32,
            (&raw const value).cast::<c_void>(),
        )
    };
    status(code, "set mute")
}
