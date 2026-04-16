//! macOS-specific window enumeration (auto-snap).
//!
//! v0.1 MVP leaves this as a stub returning an empty list.
//! v0.2 will fill this in using `CGWindowListCopyWindowInfo` — note this
//! requires Screen Recording permission to receive window titles / bounds.

use pikpin_core::{WindowEnumerator, WindowInfo};

pub struct MacWindowEnumerator;

impl MacWindowEnumerator {
    pub fn new() -> Self {
        Self
    }
}

impl WindowEnumerator for MacWindowEnumerator {
    fn enumerate(&self) -> Vec<WindowInfo> {
        // TODO(v0.2): CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, 0)
        //             filter kCGWindowLayer == 0, read kCGWindowBounds.
        Vec::new()
    }
}
