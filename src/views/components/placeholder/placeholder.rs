use crate::views::components::common::{colors, mix};
use eframe::egui;
use std::time::Duration;

pub fn placeholder(ui: &mut egui::Ui, width: f32, height: f32) -> egui::Response {
    let c = colors(ui);
    let time = ui.input(|input| input.time) as f32;
    let amount = (time * 3.0).sin() * 0.5 + 0.5;
    let fill = mix(c.border, c.subtle, amount * 0.6);
    let width = width.min(ui.available_width()).max(0.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    ui.painter().rect_filled(rect, 4, fill);
    ui.ctx().request_repaint_after(Duration::from_millis(50));
    response
}

pub fn placeholder_rows(ui: &mut egui::Ui, rows: usize) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        for index in 0..rows {
            let mut width = ui.available_width();
            if index % 3 == 2 {
                width *= 0.7;
            }
            placeholder(ui, width, 18.0);
        }
    });
}
