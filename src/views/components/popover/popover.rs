use crate::views::components::common::{colors, popup, stroke};
use eframe::egui::{self, RichText};

/// Opens a floating panel when the anchor widget is clicked.
pub fn popover<R>(
    ui: &mut egui::Ui,
    anchor: &egui::Response,
    title: &str,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    let frame = popup(ui).inner_margin(egui::Margin::same(12));
    let result = egui::Popup::from_toggle_button_response(anchor)
        .frame(frame)
        .gap(8.0)
        .width(280.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(280.0);
            if !title.is_empty() {
                let c = colors(ui);
                ui.label(RichText::new(title).size(15.0).strong().color(c.text));
                ui.add_space(4.0);
                let (line, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .hline(line.x_range(), line.center().y, stroke(c.border));
                ui.add_space(4.0);
            }
            contents(ui)
        });

    match result {
        Some(result) => Some(result.inner),
        None => None,
    }
}
