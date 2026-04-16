//! Bottom + side toolbars for the overlay.

use egui::{Color32, Response, RichText, Ui};
use pikpin_annotate::canvas::Tool;
use pikpin_annotate::model::{Color, StrokeStyle};

/// The set of discrete user actions the toolbar can request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarAction {
    None,
    PickTool(Tool),
    Undo,
    Redo,
    Ocr,         // stub in v0.1
    Pin,         // stub in v0.1 (reserved)
    Save,
    Copy,
    Close,
    Duplicate,   // stub in v0.1 (reserved)
    Translate,   // stub in v0.1 (reserved)
}

/// Show the bottom toolbar inside `ui`. Returns the action the user picked
/// this frame, or `None`.
pub fn show_bottom_toolbar(ui: &mut Ui, current: Tool, style: &mut StrokeStyle) -> ToolbarAction {
    let mut action = ToolbarAction::None;

    ui.horizontal(|ui| {
        if tool_button(ui, "▭", "矩形", current == Tool::Rect).clicked() {
            action = ToolbarAction::PickTool(Tool::Rect);
        }
        if tool_button(ui, "✏", "画笔", current == Tool::Pen).clicked() {
            action = ToolbarAction::PickTool(Tool::Pen);
        }
        if tool_button(ui, "↗", "箭头", current == Tool::Arrow).clicked() {
            action = ToolbarAction::PickTool(Tool::Arrow);
        }
        if tool_button(ui, "T", "文字", current == Tool::Text).clicked() {
            action = ToolbarAction::PickTool(Tool::Text);
        }
        if tool_button(ui, "①", "序号", current == Tool::Number).clicked() {
            action = ToolbarAction::PickTool(Tool::Number);
        }
        if tool_button(ui, "▦", "马赛克", current == Tool::Mosaic).clicked() {
            action = ToolbarAction::PickTool(Tool::Mosaic);
        }
        if tool_button(ui, "◇", "橡皮擦", current == Tool::Eraser).clicked() {
            action = ToolbarAction::PickTool(Tool::Eraser);
        }

        ui.separator();

        if icon_button(ui, "↶", "撤销").clicked() { action = ToolbarAction::Undo; }
        if icon_button(ui, "↷", "重做").clicked() { action = ToolbarAction::Redo; }

        ui.separator();

        // Reserved buttons — disabled in v0.1.
        ui.add_enabled_ui(false, |ui| {
            let _ = icon_button(ui, "⎘", "OCR (v0.2)");
            let _ = icon_button(ui, "📌", "贴图 (v0.2)");
        });

        if icon_button(ui, "⬇", "保存").clicked() { action = ToolbarAction::Save; }
        if icon_button(ui, "✂", "复制").clicked() { action = ToolbarAction::Copy; }

        ui.add_enabled_ui(false, |ui| {
            let _ = icon_button(ui, "🗎", "另存 (v0.2)");
            let _ = icon_button(ui, "⇄", "翻译 (v0.2)");
        });

        if icon_button(ui, "✕", "关闭 (Esc)").clicked() { action = ToolbarAction::Close; }

        ui.separator();

        // Color palette
        for c in [Color::RED, Color::GREEN, Color::BLUE, Color::YELLOW, Color::BLACK, Color::WHITE] {
            if color_swatch(ui, c, style.color == c).clicked() {
                style.color = c;
            }
        }

        ui.add(egui::Slider::new(&mut style.width, 1.0..=12.0).text("粗细"));
    });

    action
}

fn tool_button(ui: &mut Ui, icon: &str, tip: &str, active: bool) -> Response {
    let text = RichText::new(icon).size(18.0);
    let btn = egui::Button::new(text)
        .fill(if active { Color32::from_rgb(0x1E, 0x8F, 0xFF) } else { Color32::TRANSPARENT })
        .min_size(egui::vec2(32.0, 32.0));
    ui.add(btn).on_hover_text(tip)
}

fn icon_button(ui: &mut Ui, icon: &str, tip: &str) -> Response {
    let text = RichText::new(icon).size(18.0);
    ui.add(egui::Button::new(text).min_size(egui::vec2(32.0, 32.0)))
        .on_hover_text(tip)
}

fn color_swatch(ui: &mut Ui, c: Color, active: bool) -> Response {
    let size = if active { egui::vec2(22.0, 22.0) } else { egui::vec2(18.0, 18.0) };
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let painter = ui.painter();
    let color = Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a);
    painter.rect_filled(rect, 3.0, color);
    if active {
        painter.rect_stroke(rect.expand(1.5), 3.0, egui::Stroke::new(1.5, Color32::WHITE));
    }
    resp
}
