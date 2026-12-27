use crate::views::components::common::{accent_text, colors, Variant};
use eframe::egui::{self, RichText};

/// Returns the index of the clicked breadcrumb. The last item is the current page.
pub fn breadcrumb(ui: &mut egui::Ui, items: &[&str]) -> Option<usize> {
    let c = colors(ui);
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (index, item) in items.iter().enumerate() {
            if index + 1 == items.len() {
                ui.label(RichText::new(*item).size(14.0).color(c.muted));
            } else {
                let link = ui.add(
                    egui::Label::new(
                        RichText::new(*item)
                            .size(14.0)
                            .color(accent_text(ui, Variant::Primary)),
                    )
                    .sense(egui::Sense::click()),
                );
                if link
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    clicked = Some(index);
                }
                ui.label(RichText::new("/").size(14.0).color(c.muted));
            }
        }
    });
    clicked
}

/// Breadcrumbs on a single line that can scroll horizontally for long paths.
pub fn breadcrumb_scroll(ui: &mut egui::Ui, id: &str, items: &[&str], width: f32) -> Option<usize> {
    let c = colors(ui);
    let mut clicked = None;
    egui::Frame::NONE
        .fill(c.subtle)
        .stroke(crate::views::components::common::stroke(c.border))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            let inner_width = (width - 22.0).max(20.0);
            ui.set_min_width(inner_width);
            ui.set_max_width(inner_width);
            ui.set_min_height(20.0);
            egui::ScrollArea::horizontal()
                .id_salt(id)
                .max_height(22.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for (index, item) in items.iter().enumerate() {
                            if index > 0 && !(index == 1 && items[0] == "/") {
                                ui.label(RichText::new("/").size(13.0).color(c.muted));
                            }
                            if index + 1 == items.len() {
                                ui.add(
                                    egui::Label::new(RichText::new(*item).size(13.0).color(c.text))
                                        .extend(),
                                );
                            } else {
                                let link = ui.add(
                                    egui::Label::new(
                                        RichText::new(*item)
                                            .size(13.0)
                                            .color(accent_text(ui, Variant::Primary)),
                                    )
                                    .extend()
                                    .sense(egui::Sense::click()),
                                );
                                if link
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    clicked = Some(index);
                                }
                            }
                        }
                    });
                });
        });
    clicked
}
