//! Pikpin entry point.
//!
//! Architecture:
//! - One invisible main eframe viewport holds the event loop, so tray and
//!   global-hotkey events can be polled each frame.
//! - When the hotkey fires, we capture the primary monitor and show an
//!   immediate viewport containing the `OverlayApp`.
//! - When the overlay finishes, we consume its `OverlayOutcome` (Save / Copy
//!   / Cancel) from the main loop.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod export;
mod runtime;

use anyhow::{Context as _, Result};
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    tracing::info!("pikpin v{} starting", env!("CARGO_PKG_VERSION"));

    let config = pikpin_core::Config::load_or_default()
        .context("loading config")?;

    runtime::run(config)
}
