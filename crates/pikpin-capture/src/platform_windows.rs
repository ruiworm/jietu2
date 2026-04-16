//! Windows-specific window enumeration (auto-snap).
//!
//! v0.1 MVP leaves this as a stub returning an empty list — overlay selection
//! works without it. v0.2 will fill this in using `EnumWindows` +
//! `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)`.

use pikpin_core::{WindowEnumerator, WindowInfo};

pub struct WindowsWindowEnumerator;

impl WindowsWindowEnumerator {
    pub fn new() -> Self {
        Self
    }
}

impl WindowEnumerator for WindowsWindowEnumerator {
    fn enumerate(&self) -> Vec<WindowInfo> {
        // TODO(v0.2): EnumWindows + DWMWA_EXTENDED_FRAME_BOUNDS + DWMWA_CLOAKED filter.
        Vec::new()
    }
}
