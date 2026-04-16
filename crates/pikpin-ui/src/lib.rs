//! egui components used by the pikpin app.
//!
//! The overlay is an [`eframe::App`] that takes a captured monitor frame
//! and drives the full "select → annotate → export" flow. When the user
//! finishes, it returns a [`OverlayOutcome`] to the app layer via the
//! callback passed at construction time.

pub mod overlay;
pub mod toolbar;

pub use overlay::{OverlayApp, OverlayOutcome};
