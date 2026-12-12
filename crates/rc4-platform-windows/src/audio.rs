use rc4_platform::PlatformError;
use rc4_proto::VolumeState;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};

use crate::win::com_init;

fn endpoint() -> Result<IAudioEndpointVolume, PlatformError> {
    com_init();
    // SAFETY: COM is initialised on this thread; the interfaces are reference counted.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .map_err(|_| PlatformError::Unsupported)?;
        let device = devices
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|_| PlatformError::Unsupported)?;
        device
            .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
            .map_err(|_| PlatformError::Unsupported)
    }
}

pub fn get() -> Result<VolumeState, PlatformError> {
    let volume = endpoint()?;
    // SAFETY: plain getters on a live interface.
    let (level, muted) = unsafe { (volume.GetMasterVolumeLevelScalar(), volume.GetMute()) };
    Ok(VolumeState {
        level: f64::from(level.map_err(crate::win::internal)?),
        muted: muted.map_err(crate::win::internal)?.as_bool(),
    })
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "the level is clamped to 0..=1"
)]
pub fn set_level(level: f64) -> Result<(), PlatformError> {
    let volume = endpoint()?;
    // SAFETY: a null event context is allowed.
    unsafe { volume.SetMasterVolumeLevelScalar(level.clamp(0.0, 1.0) as f32, std::ptr::null()) }
        .map_err(crate::win::internal)
}

pub fn set_muted(muted: bool) -> Result<(), PlatformError> {
    let volume = endpoint()?;
    // SAFETY: a null event context is allowed.
    unsafe { volume.SetMute(muted, std::ptr::null()) }.map_err(crate::win::internal)
}
