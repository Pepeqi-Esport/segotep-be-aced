use crate::views::components::common::{colors, Variant};
use eframe::egui::{self, RichText};

pub fn spinner(ui: &mut egui::Ui, variant: Variant, size: f32) -> egui::Response {
    ui.add(egui::Spinner::new().size(size).color(variant.color()))
}

pub fn loading(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        spinner(ui, Variant::Primary, 18.0);
        ui.label(RichText::new(text).color(colors(ui).muted));
    });
}
