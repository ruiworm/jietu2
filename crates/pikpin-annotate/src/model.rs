//! Annotation data model.
//!
//! Coordinates are **local to the selected region** (0..shot.width, 0..shot.height),
//! so annotations survive repositioning of the selection after capture.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const RED: Self = Self { r: 0xE4, g: 0x38, b: 0x3A, a: 0xFF };
    pub const GREEN: Self = Self { r: 0x2E, g: 0xA4, b: 0x3F, a: 0xFF };
    pub const BLUE: Self = Self { r: 0x1E, g: 0x8F, b: 0xFF, a: 0xFF };
    pub const YELLOW: Self = Self { r: 0xFF, g: 0xC4, b: 0x3D, a: 0xFF };
    pub const BLACK: Self = Self { r: 0x1F, g: 0x1F, b: 0x1F, a: 0xFF };
    pub const WHITE: Self = Self { r: 0xF5, g: 0xF5, b: 0xF5, a: 0xFF };

    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self { Self { r, g, b, a } }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrokeStyle {
    pub color: Color,
    pub width: f32,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self { color: Color::RED, width: 3.0 }
    }
}

/// A single free-hand pen stroke — a polyline through physical pixel coords.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PenStroke {
    pub points: Vec<(f32, f32)>,
    pub style: StrokeStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Annotation {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        style: StrokeStyle,
        filled: bool,
    },
    Arrow {
        from: (f32, f32),
        to: (f32, f32),
        style: StrokeStyle,
    },
    Pen(PenStroke),
    Text {
        x: f32,
        y: f32,
        text: String,
        size: f32,
        color: Color,
    },
    /// Numbered marker (1, 2, 3, …). `index` is the user-facing number.
    Number {
        cx: f32,
        cy: f32,
        index: u32,
        color: Color,
    },
    /// Mosaic / pixelate region.
    Mosaic {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        /// Size of one mosaic block in pixels.
        block: u32,
    },
}
