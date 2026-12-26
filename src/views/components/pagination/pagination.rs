use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::common::Variant;
use eframe::egui;

/// Pages start at 1. Returns true when the current page changes.
pub fn pagination(ui: &mut egui::Ui, current: &mut usize, total: usize) -> bool {
    if total == 0 {
        *current = 1;
        return false;
    }
    let previous = *current;
    if *current < 1 {
        *current = 1;
    }
    if *current > total {
        *current = total;
    }

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if Button::new("Previous")
            .variant(Variant::Secondary)
            .outline()
            .size(ButtonSize::Small)
            .enabled(*current > 1)
            .show(ui)
            .clicked()
        {
            *current -= 1;
        }

        let mut pages: Vec<usize> = Vec::new();
        pages.push(1);
        let start = current.saturating_sub(2).max(1);
        let end = current.saturating_add(2).min(total);
        for page in start..=end {
            if !pages.contains(&page) {
                pages.push(page);
            }
        }
        if !pages.contains(&total) {
            pages.push(total);
        }

        let mut last = 0;
        for page in pages {
            if page > last + 1 {
                ui.label("...");
            }
            let label = page.to_string();
            let mut button = Button::new(&label)
                .variant(Variant::Primary)
                .size(ButtonSize::Small);
            if page != *current {
                button = button.outline();
            }
            if button.show(ui).clicked() {
                *current = page;
            }
            last = page;
        }

        if Button::new("Next")
            .variant(Variant::Secondary)
            .outline()
            .size(ButtonSize::Small)
            .enabled(*current < total)
            .show(ui)
            .clicked()
        {
            *current += 1;
        }
    });
    previous != *current
}
