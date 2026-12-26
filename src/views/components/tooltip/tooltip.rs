use eframe::egui::{self, Color32, RichText};

pub fn tooltip(response: egui::Response, text: &str) -> egui::Response {
    let mut tooltip = egui::Tooltip::for_enabled(&response);
    if !response.enabled() {
        tooltip = egui::Tooltip::for_disabled(&response);
    }
    tooltip.popup = tooltip.popup.frame(
        egui::Frame::NONE
            .fill(Color32::from_rgb(33, 37, 41))
            .corner_radius(6)
            .inner_margin(egui::Margin::symmetric(10, 6)),
    );
    tooltip.width(260.0).show(|ui| {
        ui.label(RichText::new(text).size(13.0).color(Color32::WHITE));
    });
    response
}
