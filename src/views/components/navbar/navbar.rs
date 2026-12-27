use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::common::{colors, set_state, state, stroke, Variant};
use crate::views::components::tabs::{tabs, TabStyle};
use eframe::egui::{self, Color32, RichText};

/// Navigation bar that collapses into a menu on narrow screens.
pub fn navbar(
    ui: &mut egui::Ui,
    id: &str,
    brand: &str,
    items: &[&str],
    active: &mut usize,
    dark: bool,
    right: impl FnOnce(&mut egui::Ui),
) -> bool {
    let mut c = colors(ui);
    if dark {
        c.surface = Variant::Dark.color();
        c.text = Color32::WHITE;
        c.border = Color32::from_rgb(73, 80, 87);
    }
    let menu_id = ui.make_persistent_id(id).with("navbar_menu");
    let mut changed = false;

    egui::Frame::NONE
        .fill(c.surface)
        .stroke(stroke(c.border))
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if dark {
                ui.visuals_mut().dark_mode = true;
                ui.visuals_mut().override_text_color = Some(Color32::WHITE);
            }
            let compact = ui.available_width() < 700.0;
            let mut expanded = state(ui.ctx(), menu_id, false);

            ui.horizontal(|ui| {
                ui.label(RichText::new(brand).size(18.0).strong().color(c.text));
                ui.add_space(16.0);
                if compact {
                    if Button::new("Menu")
                        .variant(Variant::Secondary)
                        .outline()
                        .size(ButtonSize::Small)
                        .show(ui)
                        .clicked()
                    {
                        expanded = !expanded;
                    }
                } else {
                    changed = tabs(ui, items, active, TabStyle::Pills);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
            });

            if compact && expanded {
                ui.add_space(8.0);
                changed = tabs(ui, items, active, TabStyle::Pills);
                if changed {
                    expanded = false;
                }
            }
            set_state(ui.ctx(), menu_id, expanded);
        });
    changed
}

/// Navigation bar for custom menus, such as the application's account and settings menus.
pub fn navbar_custom(ui: &mut egui::Ui, menus: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_centered(|ui| {
        menus(ui);
    });
}
