use crate::views::components::common::{colors, stroke, Variant};
use eframe::egui::{self, RichText};

pub fn collapse<R>(
    ui: &mut egui::Ui,
    id: &str,
    title: &str,
    open: &mut bool,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    let c = colors(ui);
    let id = ui.make_persistent_id(id);
    let mut result = None;
    egui::Frame::NONE
        .fill(c.surface)
        .stroke(stroke(c.border))
        .corner_radius(6)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut arrow = "+";
            let mut text_color = c.text;
            if *open {
                arrow = "-";
                text_color = crate::views::components::common::accent_text(ui, Variant::Primary);
            }
            let header = egui::Button::new(
                RichText::new(format!("{arrow}   {title}"))
                    .size(14.0)
                    .color(text_color),
            )
            .frame(false)
            .min_size(egui::vec2(ui.available_width(), 38.0));
            if ui
                .add(header)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                *open = !*open;
            }

            let amount = ui.ctx().animate_bool_with_time(id, *open, 0.15);
            if amount > 0.0 {
                egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.multiply_opacity(amount);
                        result = Some(contents(ui));
                    });
            }
        });
    result
}
