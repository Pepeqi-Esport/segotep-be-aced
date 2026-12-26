use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::common::Variant;
use eframe::egui;

pub fn button_group<R>(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        contents(ui)
    })
    .inner
}

/// Returns the index of the clicked button.
pub fn actions(ui: &mut egui::Ui, items: &[(&str, Variant)], size: ButtonSize) -> Option<usize> {
    button_group(ui, |ui| {
        let mut clicked = None;
        for (index, (label, variant)) in items.iter().enumerate() {
            if Button::new(label)
                .variant(*variant)
                .size(size)
                .outline()
                .show(ui)
                .clicked()
            {
                clicked = Some(index);
            }
        }
        clicked
    })
}
