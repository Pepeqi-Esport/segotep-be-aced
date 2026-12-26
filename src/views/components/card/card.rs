use crate::views::components::common::{colors, panel};
use eframe::egui::{self, RichText};

pub fn card<R>(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    panel(ui)
        .inner_margin(egui::Margin::same(24))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                ui.label(
                    RichText::new(title)
                        .size(18.0)
                        .strong()
                        .color(colors(ui).text),
                );
                ui.add_space(12.0);
            }
            body(ui)
        })
        .inner
}

pub fn card_with_footer<R>(
    ui: &mut egui::Ui,
    title: &str,
    body: impl FnOnce(&mut egui::Ui) -> R,
    footer: impl FnOnce(&mut egui::Ui),
) -> R {
    card(ui, title, |ui| {
        let result = body(ui);
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        footer(ui);
        result
    })
}
