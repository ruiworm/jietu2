//! Persistent user configuration.

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("toml parse: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("toml serialize: {0}")]
    Serialize(#[from] toml::ser::Error),
    #[error("could not resolve a config directory for this platform")]
    NoConfigDir,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Global hotkey string, parsed by `global-hotkey` at startup.
    /// Example: "F1", "Ctrl+Shift+A".
    pub hotkey: String,
    /// Default directory when user chooses "Save As". `None` = last-used.
    pub default_save_dir: Option<PathBuf>,
    /// Default output format. One of `"png"`, `"jpg"`, `"webp"`.
    pub default_format: String,
    /// JPG/WebP quality 1..=100.
    pub quality: u8,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: "F1".to_string(),
            default_save_dir: None,
            default_format: "png".to_string(),
            quality: 92,
        }
    }
}

impl Config {
    /// Path to the on-disk config file for this OS user.
    pub fn file_path() -> Result<PathBuf, ConfigError> {
        let dirs = ProjectDirs::from("dev", "pikpin", "pikpin").ok_or(ConfigError::NoConfigDir)?;
        Ok(dirs.config_dir().join("config.toml"))
    }

    /// Load config from disk, returning defaults (and creating the file) if missing.
    pub fn load_or_default() -> Result<Self, ConfigError> {
        let path = Self::file_path()?;
        if path.exists() {
            let s = std::fs::read_to_string(&path)?;
            Ok(toml::from_str(&s)?)
        } else {
            let cfg = Self::default();
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, toml::to_string_pretty(&cfg)?)?;
            Ok(cfg)
        }
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        let path = Self::file_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, toml::to_string_pretty(self)?)?;
        Ok(())
    }
}
