//! Full-screen selection + annotation overlay.
//!
//! Built as an `eframe::App` so the app layer can spawn it in a dedicated
//! viewport configured to be borderless, transparent, always-on-top, and
//! fullscreen on the target monitor.

use eframe::egui::{self, Color32, ColorImage, Context, Pos2, Rect, Stroke, TextureHandle, Vec2};
use image::RgbaImage;
use pikpin_annotate::canvas::{Canvas, Tool};
use pikpin_annotate::model::{Annotation, Color as ModelColor};
use pikpin_annotate::render;
use pikpin_core::MonitorFrame;

use crate::toolbar::{show_bottom_toolbar, ToolbarAction};

/// The result of the overlay flow, consumed by the app layer.
#[derive(Debug)]
pub enum OverlayOutcome {
    /// User confirmed via "Save" — hand back the flattened RGBA image
    /// and the original selection rect (in monitor coords).
    Save { image: RgbaImage, source_rect: pikpin_core::Rect },
    /// User confirmed via "Copy" — same payload, different sink.
    Copy { image: RgbaImage, source_rect: pikpin_core::Rect },
    /// User cancelled (Esc, X, or window closed).
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// Still dragging out / resizing the selection.
    Selecting,
    /// Selection fixed, toolbar visible, user annotates.
    Annotating,
}

pub struct OverlayApp {
    // Input
    frame: MonitorFrame,
    // Cached texture uploaded to GPU on first frame.
    bg_texture: Option<TextureHandle>,
    // Flattened background + annotations, for preview and export.
    phase: Phase,

    selection: Option<Rect>,
    /// Anchor while dragging a new selection.
    drag_anchor: Option<Pos2>,

    canvas: Canvas,
    // In-progress shape being drawn this frame.
    pending: Pending,

    // Where to push the final result. The app layer polls `outcome`.
    pub outcome: Option<OverlayOutcome>,
}

#[derive(Debug, Default)]
struct Pending {
    /// Start point of in-progress rect/arrow.
    start: Option<Pos2>,
    /// Accumulating free-hand stroke (pen tool).
    pen_points: Vec<(f32, f32)>,
}

impl OverlayApp {
    pub fn new(frame: MonitorFrame) -> Self {
        Self {
            frame,
            bg_texture: None,
            phase: Phase::Selecting,
            selection: None,
            drag_anchor: None,
            canvas: Canvas::new(),
            pending: Pending::default(),
            outcome: None,
        }
    }

    fn ensure_texture(&mut self, ctx: &Context) -> TextureHandle {
        if let Some(tex) = &self.bg_texture {
            return tex.clone();
        }
        let (w, h) = (self.frame.image.width() as usize, self.frame.image.height() as usize);
        let pixels = self.frame.image.as_raw();
        let color_image = ColorImage::from_rgba_unmultiplied([w, h], pixels);
        let tex = ctx.load_texture("pikpin_bg", color_image, egui::TextureOptions::LINEAR);
        self.bg_texture = Some(tex.clone());
        tex
    }

    /// Convert a screen-coord point into local (selection-rect) coords.
    fn to_local(&self, p: Pos2) -> Option<(f32, f32)> {
        let sel = self.selection?;
        Some((p.x - sel.min.x, p.y - sel.min.y))
    }

    fn handle_selection(&mut self, resp: &egui::Response) {
        if resp.drag_started() {
            self.drag_anchor = resp.interact_pointer_pos();
            self.selection = None;
        }
        if let (Some(anchor), Some(cur)) = (self.drag_anchor, resp.interact_pointer_pos()) {
            let min = Pos2::new(anchor.x.min(cur.x), anchor.y.min(cur.y));
            let max = Pos2::new(anchor.x.max(cur.x), anchor.y.max(cur.y));
            self.selection = Some(Rect::from_min_max(min, max));
        }
        if resp.drag_stopped() {
            self.drag_anchor = None;
            if let Some(sel) = self.selection {
                if sel.width() > 4.0 && sel.height() > 4.0 {
                    self.phase = Phase::Annotating;
                }
            }
        }
    }

    fn handle_annotation_input(&mut self, ctx: &Context, resp: &egui::Response) {
        let Some(sel) = self.selection else { return };

        // Don't accept input outside the selection.
        let inside = resp.interact_pointer_pos().map(|p| sel.contains(p)).unwrap_or(false);

        match self.canvas.tool {
            Tool::None => {}
            Tool::Rect | Tool::Arrow | Tool::Mosaic => {
                if inside && resp.drag_started() {
                    self.pending.start = resp.interact_pointer_pos();
                }
                if resp.drag_stopped() {
                    if let (Some(a), Some(b)) = (self.pending.start.take(), resp.interact_pointer_pos()) {
                        let ax = a.x - sel.min.x;
                        let ay = a.y - sel.min.y;
                        let bx = b.x - sel.min.x;
                        let by = b.y - sel.min.y;
                        match self.canvas.tool {
                            Tool::Rect => self.canvas.push(Annotation::Rect {
                                x: ax.min(bx),
                                y: ay.min(by),
                                w: (ax - bx).abs(),
                                h: (ay - by).abs(),
                                style: self.canvas.style,
                                filled: false,
                            }),
                            Tool::Arrow => self.canvas.push(Annotation::Arrow {
                                from: (ax, ay),
                                to: (bx, by),
                                style: self.canvas.style,
                            }),
                            Tool::Mosaic => self.canvas.push(Annotation::Mosaic {
                                x: ax.min(bx),
                                y: ay.min(by),
                                w: (ax - bx).abs(),
                                h: (ay - by).abs(),
                                block: 12,
                            }),
                            _ => {}
                        }
                    }
                }
            }
            Tool::Pen => {
                if inside && resp.dragged() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        self.pending.pen_points.push((p.x - sel.min.x, p.y - sel.min.y));
                    }
                }
                if resp.drag_stopped() && !self.pending.pen_points.is_empty() {
                    let pts = std::mem::take(&mut self.pending.pen_points);
                    self.canvas.commit_pen_stroke(pts, self.canvas.style);
                }
            }
            Tool::Eraser => {
                if inside && (resp.clicked() || resp.dragged()) {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let (lx, ly) = (p.x - sel.min.x, p.y - sel.min.y);
                        self.canvas.erase_at(lx, ly);
                    }
                }
            }
            Tool::Number => {
                if inside && resp.clicked() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let idx = self.canvas.take_number();
                        self.canvas.push(Annotation::Number {
                            cx: p.x - sel.min.x,
                            cy: p.y - sel.min.y,
                            index: idx,
                            color: self.canvas.style.color,
                        });
                    }
                }
            }
            Tool::Text => {
                // v0.1: simple placeholder — click places a short label.
                // v0.2 will add in-place text entry.
                if inside && resp.clicked() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        self.canvas.push(Annotation::Text {
                            x: p.x - sel.min.x,
                            y: p.y - sel.min.y,
                            text: "Text".to_string(),
                            size: 20.0,
                            color: self.canvas.style.color,
                        });
                    }
                }
            }
        }

        // Global shortcuts.
        if ctx.input(|i| i.key_pressed(egui::Key::Z) && i.modifiers.ctrl) {
            if ctx.input(|i| i.modifiers.shift) { self.canvas.redo(); } else { self.canvas.undo(); }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Y) && i.modifiers.ctrl) {
            self.canvas.redo();
        }
    }

    fn paint_background(&self, painter: &egui::Painter, screen_rect: Rect, tex: &TextureHandle) {
        painter.image(
            tex.id(),
            screen_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    fn paint_mask(&self, painter: &egui::Painter, screen_rect: Rect) {
        let mask = Color32::from_black_alpha(140);
        match self.selection {
            None => painter.rect_filled(screen_rect, 0.0, mask),
            Some(sel) => {
                // Four rects around the selection.
                let top = Rect::from_min_max(screen_rect.min, Pos2::new(screen_rect.max.x, sel.min.y));
                let bottom = Rect::from_min_max(Pos2::new(screen_rect.min.x, sel.max.y), screen_rect.max);
                let left = Rect::from_min_max(Pos2::new(screen_rect.min.x, sel.min.y), Pos2::new(sel.min.x, sel.max.y));
                let right = Rect::from_min_max(Pos2::new(sel.max.x, sel.min.y), Pos2::new(screen_rect.max.x, sel.max.y));
                for r in [top, bottom, left, right] {
                    if r.width() > 0.0 && r.height() > 0.0 {
                        painter.rect_filled(r, 0.0, mask);
                    }
                }
                // Outline
                painter.rect_stroke(sel, 0.0, Stroke::new(1.5, Color32::from_rgb(0x1E, 0x8F, 0xFF)));
            }
        }
    }

    fn paint_annotations(&self, painter: &egui::Painter) {
        let Some(sel) = self.selection else { return };
        let origin = sel.min;
        for a in self.canvas.annotations() {
            paint_annotation(painter, origin, a);
        }
        // In-progress pen preview
        if !self.pending.pen_points.is_empty() {
            let pts: Vec<Pos2> = self.pending.pen_points.iter()
                .map(|(x, y)| Pos2::new(origin.x + *x, origin.y + *y))
                .collect();
            painter.add(egui::Shape::line(pts, Stroke::new(self.canvas.style.width, color_to_egui(self.canvas.style.color))));
        }
    }

    fn paint_size_badge(&self, painter: &egui::Painter) {
        let Some(sel) = self.selection else { return };
        let text = format!("{} × {}", sel.width() as u32, sel.height() as u32);
        let pos = Pos2::new(sel.min.x + 4.0, (sel.min.y - 22.0).max(4.0));
        painter.rect_filled(
            Rect::from_min_size(pos, Vec2::new(text.len() as f32 * 9.0 + 8.0, 18.0)),
            3.0,
            Color32::from_black_alpha(180),
        );
        painter.text(
            pos + Vec2::new(4.0, 2.0),
            egui::Align2::LEFT_TOP,
            text,
            egui::FontId::monospace(12.0),
            Color32::WHITE,
        );
    }

    fn export_image(&self) -> Option<(RgbaImage, pikpin_core::Rect)> {
        let sel = self.selection?;
        // Map screen-space rect back into monitor-pixel-space rect.
        // Overlay viewport is 1:1 with physical pixels of the monitor (we ask
        // eframe to build it that way), so screen coords == pixel coords here.
        let x = sel.min.x as i32;
        let y = sel.min.y as i32;
        let w = sel.width() as u32;
        let h = sel.height() as u32;
        if w == 0 || h == 0 { return None; }
        let src = &self.frame.image;
        // Clamp to source bounds.
        let x = x.clamp(0, src.width() as i32 - 1);
        let y = y.clamp(0, src.height() as i32 - 1);
        let w = w.min(src.width() - x as u32);
        let h = h.min(src.height() - y as u32);
        let mut cropped = image::imageops::crop_imm(src, x as u32, y as u32, w, h).to_image();
        render::render_onto(&mut cropped, self.canvas.annotations());
        Some((cropped, pikpin_core::Rect::new(x, y, w, h)))
    }
}

fn color_to_egui(c: ModelColor) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

fn paint_annotation(painter: &egui::Painter, origin: Pos2, a: &Annotation) {
    match a {
        Annotation::Rect { x, y, w, h, style, filled } => {
            let rect = Rect::from_min_size(origin + Vec2::new(*x, *y), Vec2::new(*w, *h));
            let color = color_to_egui(style.color);
            if *filled {
                painter.rect_filled(rect, 0.0, color);
            } else {
                painter.rect_stroke(rect, 0.0, Stroke::new(style.width, color));
            }
        }
        Annotation::Arrow { from, to, style } => {
            let a = origin + Vec2::new(from.0, from.1);
            let b = origin + Vec2::new(to.0, to.1);
            painter.arrow(a, b - a, Stroke::new(style.width, color_to_egui(style.color)));
        }
        Annotation::Pen(stroke) => {
            let pts: Vec<Pos2> = stroke.points.iter()
                .map(|(x, y)| origin + Vec2::new(*x, *y))
                .collect();
            painter.add(egui::Shape::line(pts, Stroke::new(stroke.style.width, color_to_egui(stroke.style.color))));
        }
        Annotation::Text { x, y, text, size, color } => {
            painter.text(
                origin + Vec2::new(*x, *y),
                egui::Align2::LEFT_TOP,
                text,
                egui::FontId::proportional(*size),
                color_to_egui(*color),
            );
        }
        Annotation::Number { cx, cy, index, color } => {
            let c = origin + Vec2::new(*cx, *cy);
            painter.circle_filled(c, 14.0, color_to_egui(*color));
            painter.text(
                c,
                egui::Align2::CENTER_CENTER,
                index.to_string(),
                egui::FontId::proportional(14.0),
                Color32::WHITE,
            );
        }
        Annotation::Mosaic { x, y, w, h, .. } => {
            // In the live overlay we show mosaic as a hatched preview — the
            // real pixel-averaged render happens at export time.
            let rect = Rect::from_min_size(origin + Vec2::new(*x, *y), Vec2::new(*w, *h));
            painter.rect_filled(rect, 0.0, Color32::from_black_alpha(120));
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::from_gray(200)));
        }
    }
}

impl OverlayApp {
    /// Drive one frame of the overlay UI. The app layer calls this from a
    /// deferred viewport closure.
    pub fn ui(&mut self, ctx: &Context) {
        // ESC anywhere = cancel.
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.outcome = Some(OverlayOutcome::Cancelled);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        // Viewport close request (X button, Alt+F4) = cancel.
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.outcome.is_none() {
                self.outcome = Some(OverlayOutcome::Cancelled);
            }
            return;
        }
        // Enter during Selecting with a valid box = commit to Annotating.
        if self.phase == Phase::Selecting
            && ctx.input(|i| i.key_pressed(egui::Key::Enter))
            && self.selection.map(|s| s.width() > 4.0 && s.height() > 4.0).unwrap_or(false)
        {
            self.phase = Phase::Annotating;
        }

        let tex = self.ensure_texture(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let screen_rect = ui.max_rect();
                let resp = ui.allocate_rect(screen_rect, egui::Sense::click_and_drag());
                let painter = ui.painter_at(screen_rect);

                self.paint_background(&painter, screen_rect, &tex);

                match self.phase {
                    Phase::Selecting => {
                        self.handle_selection(&resp);
                    }
                    Phase::Annotating => {
                        self.handle_annotation_input(ctx, &resp);
                    }
                }

                self.paint_mask(&painter, screen_rect);
                self.paint_annotations(&painter);
                self.paint_size_badge(&painter);

                // Bottom toolbar, only in Annotating phase.
                if self.phase == Phase::Annotating {
                    if let Some(sel) = self.selection {
                        let bar_y = (sel.max.y + 10.0).min(screen_rect.max.y - 56.0);
                        let bar_pos = Pos2::new(sel.min.x, bar_y);
                        egui::Area::new(egui::Id::new("pikpin-toolbar"))
                            .fixed_pos(bar_pos)
                            .movable(false)
                            .show(ctx, |ui| {
                                egui::Frame::none()
                                    .fill(Color32::from_rgba_unmultiplied(25, 25, 28, 240))
                                    .rounding(6.0)
                                    .inner_margin(egui::Margin::same(6.0))
                                    .show(ui, |ui| {
                                        let mut style = self.canvas.style;
                                        let action = show_bottom_toolbar(ui, self.canvas.tool, &mut style);
                                        self.canvas.style = style;
                                        self.apply_action(action, ctx);
                                    });
                            });
                    }
                }
            });

        // Keep redrawing to capture drag events smoothly.
        ctx.request_repaint();
    }

    pub fn is_finished(&self) -> bool {
        self.outcome.is_some()
    }

    fn apply_action(&mut self, action: ToolbarAction, ctx: &Context) {
        match action {
            ToolbarAction::None => {}
            ToolbarAction::PickTool(t) => self.canvas.tool = t,
            ToolbarAction::Undo => self.canvas.undo(),
            ToolbarAction::Redo => self.canvas.redo(),
            ToolbarAction::Save => {
                if let Some((img, rect)) = self.export_image() {
                    self.outcome = Some(OverlayOutcome::Save { image: img, source_rect: rect });
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            ToolbarAction::Copy => {
                if let Some((img, rect)) = self.export_image() {
                    self.outcome = Some(OverlayOutcome::Copy { image: img, source_rect: rect });
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            ToolbarAction::Close => {
                self.outcome = Some(OverlayOutcome::Cancelled);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ToolbarAction::Ocr | ToolbarAction::Pin | ToolbarAction::Duplicate | ToolbarAction::Translate => {
                tracing::info!("reserved action fired; no-op in v0.1");
            }
        }
    }
}

