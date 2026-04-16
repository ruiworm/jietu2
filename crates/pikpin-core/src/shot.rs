//! Captured-screen data carriers.

use crate::geom::Rect;
use image::RgbaImage;

/// A single monitor's captured pixels, plus its placement in the virtual desktop.
pub struct MonitorFrame {
    /// Monitor bounds in the virtual desktop coordinate system (physical pixels).
    pub bounds: Rect,
    /// Scale factor (DPI) reported by the OS — 1.0, 1.25, 2.0, ...
    pub scale_factor: f32,
    /// RGBA pixels at physical resolution. `image.width() == bounds.w`.
    pub image: RgbaImage,
}

impl std::fmt::Debug for MonitorFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MonitorFrame")
            .field("bounds", &self.bounds)
            .field("scale_factor", &self.scale_factor)
            .field("image", &format!("{}x{}", self.image.width(), self.image.height()))
            .finish()
    }
}

/// A finished capture: the selected region pixels + the annotations the user added.
/// Annotations live in `pikpin-annotate` so `core` stays annotation-agnostic;
/// the app layer glues them together.
pub struct Shot {
    /// Region in the source monitor's coordinate space.
    pub source_rect: Rect,
    /// RGBA pixels of the selected region (pre-annotation).
    pub image: RgbaImage,
}

impl std::fmt::Debug for Shot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shot")
            .field("source_rect", &self.source_rect)
            .field("image", &format!("{}x{}", self.image.width(), self.image.height()))
            .finish()
    }
}
