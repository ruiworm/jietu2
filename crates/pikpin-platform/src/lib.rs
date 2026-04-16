//! Platform-specific window manipulation (Windows / macOS).
//!
//! Everything that reads or writes OS window state lives here, behind a
//! `PlatformOps` trait so the rest of the app is `cfg`-free.

use raw_window_handle::RawWindowHandle;

pub trait PlatformOps: Send + Sync {
    /// Make the given window click-through (mouse events pass to windows below).
    /// Used for Pin windows in transparent/passive mode.
    fn set_click_through(&self, handle: RawWindowHandle, on: bool);

    /// Force a Z-order higher than the default "always on top".
    /// Win: HWND_TOPMOST. Mac: NSWindow.level = .statusBar.
    fn set_always_on_top_extreme(&self, handle: RawWindowHandle);

    /// Hide the window from the taskbar / Dock. Used for the overlay selector
    /// and transient Pin windows.
    fn hide_from_taskbar(&self, handle: RawWindowHandle);
}

#[cfg(windows)]
mod win;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(not(any(windows, target_os = "macos")))]
mod stub;

#[cfg(windows)]
pub use win::Ops;
#[cfg(target_os = "macos")]
pub use mac::Ops;
#[cfg(not(any(windows, target_os = "macos")))]
pub use stub::Ops;
