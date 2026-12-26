use crate::views::components::button::close_button;
use crate::views::components::common::{Variant, accent_text, colors, mix, stroke};
use eframe::egui::{self, RichText};

/// Returns true when the user dismisses the alert.
pub fn alert(
    ui: &mut egui::Ui,
    variant: Variant,
    title: &str,
    message: &str,
    dismissible: bool,
) -> bool {
    let c = colors(ui);
    let mut dismissed = false;
    egui::Frame::NONE
        .fill(mix(c.background, variant.color(), 0.12))
        .stroke(stroke(mix(c.background, variant.color(), 0.35)))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let mut width = ui.available_width();
                if dismissible {
                    width = (width - 36.0).max(40.0);
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(width);
                        let color = accent_text(ui, variant);
                        if !title.is_empty() {
                            ui.label(RichText::new(title).strong().size(15.0).color(color));
                        }
                        ui.label(RichText::new(message).size(14.0).color(color));
                    },
                );
                if dismissible && close_button(ui).clicked() {
                    dismissed = true;
                }
            });
        });
    dismissed
}

/// Alert with custom actions on the right side.
pub fn alert_with_actions(
    ui: &mut egui::Ui,
    variant: Variant,
    title: &str,
    message: &str,
    actions: impl FnOnce(&mut egui::Ui),
) {
    let c = colors(ui);
    egui::Frame::NONE
        .fill(mix(c.background, variant.color(), 0.12))
        .stroke(stroke(mix(c.background, variant.color(), 0.35)))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    let color = accent_text(ui, variant);
                    ui.label(RichText::new(title).size(14.0).strong().color(color));
                    ui.label(RichText::new(message).size(12.5).color(c.text));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), actions);
            });
        });
}
