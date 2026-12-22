//! Everything that differs between Windows, macOS and Linux.
//! Each file offers the same names; the compiler picks one.
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(not(any(windows, target_os = "macos")), path = "linux.rs")]
mod os;
#[cfg(unix)]
mod unix;

pub use os::*;
#[cfg(unix)]
pub use unix::*;

/// The Android build that runs at full speed on this processor: (image folder, cpu name).
pub const ABI: (&str, &str) = if cfg!(target_arch = "aarch64") { ("arm64-v8a", "arm64") } else { ("x86_64", "x86_64") };
