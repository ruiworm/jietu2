//! Fallback platform implementation for unsupported OSes (Linux in v0.1).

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
    fn set_click_through(&self, _handle: RawWindowHandle, _on: bool) {}
    fn set_always_on_top_extreme(&self, _handle: RawWindowHandle) {}
    fn hide_from_taskbar(&self, _handle: RawWindowHandle) {}
}
