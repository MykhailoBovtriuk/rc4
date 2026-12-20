pub mod brightness_scale;
pub mod chords;
pub mod desktops;
pub mod icon;
pub mod kind;

#[cfg(windows)]
pub mod appearance;
#[cfg(windows)]
mod apps;
#[cfg(windows)]
mod audio;
#[cfg(windows)]
mod brightness;
#[cfg(windows)]
mod input;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod platform;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod win;

#[cfg(windows)]
pub use platform::WindowsPlatform;
