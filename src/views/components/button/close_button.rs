use crate::views::components::common::colors;
use eframe::egui::{self, Color32, Sense, Stroke};

pub fn close_button(ui: &mut egui::Ui) -> egui::Response {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::click());
    let mut color = c.muted;
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 6, c.subtle);
        color = c.text;
    } else if !response.enabled() {
        color = Color32::from_gray(160);
    }
    let center = rect.center();
    let line = Stroke::new(1.5_f32, color);
    ui.painter().line_segment(
        [
            center + egui::vec2(-5.0, -5.0),
            center + egui::vec2(5.0, 5.0),
        ],
        line,
    );
    ui.painter().line_segment(
        [
            center + egui::vec2(-5.0, 5.0),
            center + egui::vec2(5.0, -5.0),
        ],
        line,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
