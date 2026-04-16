//! macOS implementation of `PlatformOps`.
//!
//! v0.1 stubs — the overlay + basic save/copy flow does not require these.
//! v0.2 will fill these in using `objc2` + AppKit.

use crate::PlatformOps;
use raw_window_handle::RawWindowHandle;

pub struct Ops;

impl Ops {
    pub fn new() -> Self { Self }
}

impl Default for Ops {
    fn default() -> Self { Self::new() }
}

impl PlatformOps for Ops {
    fn set_click_through(&self, _handle: RawWindowHandle, _on: bool) {
        // TODO(v0.2): NSWindow.setIgnoresMouseEvents:YES
        tracing::debug!("mac set_click_through: stub");
    }

    fn set_always_on_top_extreme(&self, _handle: RawWindowHandle) {
        // TODO(v0.2): NSWindow.level = .statusBar
        tracing::debug!("mac set_always_on_top_extreme: stub");
    }

    fn hide_from_taskbar(&self, _handle: RawWindowHandle) {
        // NSApp.setActivationPolicy(.accessory) affects the whole app,
        // not a single window. Typically handled via LSUIElement=true in
        // Info.plist during packaging.
        tracing::debug!("mac hide_from_taskbar: stub");
    }
}
