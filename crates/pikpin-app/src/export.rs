//! Final-sink helpers: copy-to-clipboard and save-to-disk.

use anyhow::{Context, Result};
use image::RgbaImage;
use std::path::PathBuf;

pub fn copy_to_clipboard(img: &RgbaImage) -> Result<()> {
    let mut clipboard = arboard::Clipboard::new().context("open clipboard")?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    let data = arboard::ImageData {
        width: w,
        height: h,
        bytes: std::borrow::Cow::Borrowed(img.as_raw()),
    };
    clipboard.set_image(data).context("set clipboard image")?;
    tracing::info!("copied {}x{} to clipboard", w, h);
    Ok(())
}

/// Pop a save dialog (via rfd) and write the image in the chosen format.
/// Returns the path written, or `Ok(None)` if the user cancelled.
pub fn save_with_dialog(img: &RgbaImage, default_dir: Option<&PathBuf>, default_format: &str) -> Result<Option<PathBuf>> {
    let mut dialog = rfd::FileDialog::new()
        .set_title("保存截图")
        .set_file_name(&default_name(default_format))
        .add_filter("PNG", &["png"])
        .add_filter("JPEG", &["jpg", "jpeg"])
        .add_filter("WebP", &["webp"]);
    if let Some(dir) = default_dir {
        dialog = dialog.set_directory(dir);
    }

    let Some(path) = dialog.save_file() else { return Ok(None); };
    img.save(&path).with_context(|| format!("writing {}", path.display()))?;
    tracing::info!("saved {}", path.display());
    Ok(Some(path))
}

fn default_name(ext: &str) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("pikpin_{secs}.{ext}")
}
