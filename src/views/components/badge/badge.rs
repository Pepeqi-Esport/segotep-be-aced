use crate::views::components::common::{Variant, accent_text, colors, mix};
use eframe::egui::{self, RichText};

pub fn badge(ui: &mut egui::Ui, text: &str, variant: Variant) -> egui::Response {
    show(ui, text, variant, false)
}

pub fn subtle_badge(ui: &mut egui::Ui, text: &str, variant: Variant) -> egui::Response {
    show(ui, text, variant, true)
}

fn show(ui: &mut egui::Ui, text: &str, variant: Variant, subtle: bool) -> egui::Response {
    let (fill, color) = if subtle {
        (
            mix(colors(ui).background, variant.color(), 0.15),
            accent_text(ui, variant),
        )
    } else {
        (variant.color(), variant.text_color())
    };
    egui::Frame::NONE
        .fill(fill)
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).strong().color(color));
        })
        .response
}
