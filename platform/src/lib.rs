//! Platform abstraction layer
//! 
//! Provides traits and platform-specific implementations for input capture and injection.

mod traits;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

pub use traits::*;

#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
pub use macos::*;
