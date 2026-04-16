//! Annotation model, undo stack, and rasterization to `RgbaImage`.
//!
//! The `Canvas` owns a `Vec<Annotation>` plus an in-progress tool state.
//! v0.1 supports: rectangle, arrow, freehand pen, eraser (remove-by-hit),
//! undo/redo. Text, number markers, and mosaic/blur are modeled (so UI
//! buttons can wire up) but only the first four render in the MVP.

pub mod canvas;
pub mod model;
pub mod render;

pub use canvas::{Canvas, Tool};
pub use model::{Annotation, Color, PenStroke, StrokeStyle};
