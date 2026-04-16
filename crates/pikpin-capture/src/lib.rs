//! Screen + window capture backends.
//!
//! `XcapCapture` uses the cross-platform `xcap` crate for the pixel grab.
//! Per-OS modules handle window enumeration (auto-snap) separately since
//! xcap doesn't expose precise window frame geometry.

use image::RgbaImage;
use pikpin_core::{Error, MonitorFrame, Rect, Result, ScreenCapture};

#[cfg(windows)]
mod platform_windows;
#[cfg(target_os = "macos")]
mod platform_macos;

/// Default implementation — wraps `xcap::Monitor`.
pub struct XcapCapture;

impl XcapCapture {
    pub fn new() -> Self {
        Self
    }
}

impl Default for XcapCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenCapture for XcapCapture {
    fn capture_all(&self) -> Result<Vec<MonitorFrame>> {
        let monitors = xcap::Monitor::all().map_err(xcap_err)?;
        let mut out = Vec::with_capacity(monitors.len());
        for m in monitors {
            out.push(monitor_to_frame(&m)?);
        }
        Ok(out)
    }

    fn capture_primary(&self) -> Result<MonitorFrame> {
        let monitors = xcap::Monitor::all().map_err(xcap_err)?;
        let mut primary = None;
        for m in monitors {
            if monitor_is_primary(&m) {
                primary = Some(m);
                break;
            }
        }
        let primary = primary.ok_or_else(|| Error::Other("no primary monitor".into()))?;
        monitor_to_frame(&primary)
    }
}

fn xcap_err<E: std::fmt::Display>(e: E) -> Error {
    Error::Other(format!("xcap: {e}"))
}

fn monitor_is_primary(m: &xcap::Monitor) -> bool {
    // Newer xcap returns `XCapResult<bool>`; older returns `bool`. Handle both
    // via a trait-object-ish `Into<Option<bool>>` fallback by just probing.
    // In practice, if `is_primary` returns a Result we unwrap it; if it returns
    // a bool, the `.unwrap_or(false)` helper below is shadowed. To stay
    // compile-compatible with both, we use the `xcap::XCapResult` shape and
    // fall back on errors.
    #[allow(clippy::unnecessary_unwrap)]
    match try_primary(m) {
        Some(b) => b,
        None => false,
    }
}

fn try_primary(m: &xcap::Monitor) -> Option<bool> {
    // xcap >= 0.0.10 returns XCapResult<bool>
    let r = m.is_primary();
    r.ok()
}

fn monitor_to_frame(m: &xcap::Monitor) -> Result<MonitorFrame> {
    let x = m.x().map_err(xcap_err)?;
    let y = m.y().map_err(xcap_err)?;
    let w = m.width().map_err(xcap_err)?;
    let h = m.height().map_err(xcap_err)?;
    let scale = m.scale_factor().map_err(xcap_err)?;
    let img: RgbaImage = m.capture_image().map_err(xcap_err)?;

    Ok(MonitorFrame {
        bounds: Rect::new(x, y, w, h),
        scale_factor: scale,
        image: img,
    })
}
