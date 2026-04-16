//! Main runtime: hidden eframe app + tray + global hotkey + overlay dispatch.

use anyhow::{Context as _, Result};
use eframe::egui;
use global_hotkey::{hotkey::HotKey, GlobalHotKeyEvent, GlobalHotKeyManager};
use pikpin_capture::XcapCapture;
use pikpin_core::{Config, ScreenCapture};
use pikpin_ui::{OverlayApp, OverlayOutcome};
use std::str::FromStr;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    TrayIcon, TrayIconBuilder,
};

use crate::export;

pub fn run(config: Config) -> Result<()> {
    // Headless-ish viewport — stays invisible, just drives the event loop.
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_visible(false)
            .with_decorations(false)
            .with_inner_size([1.0, 1.0])
            .with_title("pikpin")
            .with_taskbar(false)
            .with_active(false),
        // Tray + hotkey polling needs the loop to keep running even when the
        // window isn't focused.
        run_and_return: false,
        ..Default::default()
    };

    eframe::run_native(
        "pikpin",
        native,
        Box::new(move |_cc| Ok(Box::new(AppState::new(config)?))),
    )
    .map_err(|e| anyhow::anyhow!("eframe: {e}"))?;

    Ok(())
}

struct AppState {
    config: Config,
    capture: XcapCapture,
    /// Registered hotkey id, so we can match events against it.
    hotkey_id: u32,
    /// Own the manager — dropping it unregisters the hotkey.
    _hotkey_mgr: GlobalHotKeyManager,
    /// Likewise for the tray.
    _tray: TrayIcon,
    quit_menu_id: tray_icon::menu::MenuId,
    capture_menu_id: tray_icon::menu::MenuId,

    pending_overlay: Option<OverlayApp>,
    viewport_open: bool,
}

impl AppState {
    fn new(config: Config) -> Result<Self> {
        let hotkey_mgr = GlobalHotKeyManager::new().context("init global hotkey manager")?;
        let hotkey = HotKey::from_str(&config.hotkey)
            .with_context(|| format!("parsing hotkey {:?}", config.hotkey))?;
        hotkey_mgr.register(hotkey).context("register hotkey")?;
        let hotkey_id = hotkey.id();

        // Tray menu
        let menu = Menu::new();
        let capture_item = MenuItem::new("截图 (F1)", true, None);
        let quit_item = MenuItem::new("退出", true, None);
        menu.append(&capture_item)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&quit_item)?;

        let tray = TrayIconBuilder::new()
            .with_tooltip("pikpin — 轻量截图工具")
            .with_menu(Box::new(menu))
            .with_icon(default_tray_icon())
            .build()
            .context("build tray icon")?;

        Ok(Self {
            config,
            capture: XcapCapture::new(),
            hotkey_id,
            _hotkey_mgr: hotkey_mgr,
            _tray: tray,
            quit_menu_id: quit_item.id().clone(),
            capture_menu_id: capture_item.id().clone(),
            pending_overlay: None,
            viewport_open: false,
        })
    }

    fn start_capture(&mut self) {
        if self.pending_overlay.is_some() || self.viewport_open {
            return; // already in a capture
        }
        match self.capture.capture_primary() {
            Ok(frame) => {
                tracing::info!("captured primary: {:?}", frame);
                self.pending_overlay = Some(OverlayApp::new(frame));
            }
            Err(e) => {
                tracing::error!("capture failed: {e}");
            }
        }
    }

    fn handle_outcome(&self, outcome: OverlayOutcome) {
        match outcome {
            OverlayOutcome::Cancelled => {
                tracing::info!("overlay cancelled");
            }
            OverlayOutcome::Copy { image, .. } => {
                if let Err(e) = export::copy_to_clipboard(&image) {
                    tracing::error!("copy failed: {e}");
                }
            }
            OverlayOutcome::Save { image, .. } => {
                match export::save_with_dialog(&image, self.config.default_save_dir.as_ref(), &self.config.default_format) {
                    Ok(Some(p)) => tracing::info!("saved to {}", p.display()),
                    Ok(None) => tracing::info!("save cancelled"),
                    Err(e) => tracing::error!("save failed: {e}"),
                }
            }
        }
    }

    fn poll_events(&mut self) -> bool {
        // Returns true if a quit was requested.
        let mut quit = false;

        while let Ok(evt) = GlobalHotKeyEvent::receiver().try_recv() {
            if evt.id == self.hotkey_id && evt.state == global_hotkey::HotKeyState::Pressed {
                self.start_capture();
            }
        }

        while let Ok(evt) = MenuEvent::receiver().try_recv() {
            if evt.id == self.quit_menu_id {
                quit = true;
            } else if evt.id == self.capture_menu_id {
                self.start_capture();
            }
        }

        quit
    }
}

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Force the main viewport to stay invisible and idle.
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));

        if self.poll_events() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        // Drive overlay if pending.
        if self.pending_overlay.is_some() {
            let id = egui::ViewportId::from_hash_of("pikpin-overlay");
            let builder = egui::ViewportBuilder::default()
                .with_title("pikpin overlay")
                .with_decorations(false)
                .with_transparent(true)
                .with_fullscreen(true)
                .with_resizable(false)
                .with_taskbar(false)
                .with_always_on_top();

            // Take ownership temporarily so we can pass &mut into the deferred callback.
            let mut overlay = self.pending_overlay.take().unwrap();
            self.viewport_open = true;

            ctx.show_viewport_immediate(id, builder, |vctx, _class| {
                overlay.ui(vctx);
            });

            self.viewport_open = false;
            if let Some(outcome) = overlay.outcome.take() {
                self.handle_outcome(outcome);
            } else {
                // Viewport closed without outcome (rare); restore overlay to try again next frame.
                self.pending_overlay = Some(overlay);
            }
        }

        // Idle repaint to poll tray/hotkey at a reasonable rate.
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

/// Minimal 16x16 purple square icon so the tray shows something in v0.1.
/// v0.2 will embed a real PNG via include_bytes!.
fn default_tray_icon() -> tray_icon::Icon {
    const W: u32 = 16;
    const H: u32 = 16;
    let mut rgba = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        for x in 0..W {
            let edge = x == 0 || y == 0 || x == W - 1 || y == H - 1;
            let (r, g, b) = if edge { (30, 30, 36) } else { (30, 143, 255) };
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    tray_icon::Icon::from_rgba(rgba, W, H).expect("icon")
}
