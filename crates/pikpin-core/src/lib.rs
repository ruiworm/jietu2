//! Pure domain types shared by every other pikpin crate.
//!
//! This crate has no I/O, no GUI, no platform code — it's safe to link anywhere.

pub mod config;
pub mod geom;
pub mod shot;

pub use config::{Config, ConfigError};
pub use geom::{Point, Rect, Size};
pub use shot::{MonitorFrame, Shot};

/// Error type shared across the workspace.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("config error: {0}")]
    Config(#[from] ConfigError),
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Trait implemented by platform-specific screen capture backends.
pub trait ScreenCapture: Send + Sync {
    /// Capture every connected monitor. Returns one frame per monitor in display order.
    fn capture_all(&self) -> Result<Vec<MonitorFrame>>;

    /// Capture only the primary monitor (fast path used for the MVP flow).
    fn capture_primary(&self) -> Result<MonitorFrame>;
}

/// Trait implemented by platform-specific window enumerators (used for auto-snap).
pub trait WindowEnumerator: Send + Sync {
    /// Return the list of top-level visible windows, front-to-back.
    /// Empty Vec is a valid result (no permission on macOS, or headless).
    fn enumerate(&self) -> Vec<WindowInfo>;
}

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub bounds: Rect,
    /// Platform-specific handle (HWND on Windows, window number on macOS).
    /// Opaque; only meaningful within the same platform.
    pub platform_id: u64,
}
