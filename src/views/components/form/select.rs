use crate::views::components::common::{Variant, colors, stroke};
use eframe::egui::{self, RichText};

pub fn select<T: PartialEq + Clone>(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    selected: &mut T,
    options: &[(T, &str)],
) -> bool {
    select_with_placeholder(ui, id, label, selected, options, "")
}

pub fn select_with_placeholder<T: PartialEq + Clone>(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    selected: &mut T,
    options: &[(T, &str)],
    placeholder: &str,
) -> bool {
    let c = colors(ui);
    let mut changed = false;
    ui.vertical(|ui| {
        if !label.is_empty() {
            ui.label(RichText::new(label).size(14.0).color(c.text));
        }
        let mut selected_text = placeholder;
        for (value, text) in options {
            if value == selected {
                selected_text = *text;
                break;
            }
        }
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = 36.0;
            ui.spacing_mut().button_padding = egui::vec2(10.0, 8.0);
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.weak_bg_fill = c.background;
            widgets.inactive.bg_fill = c.background;
            widgets.inactive.bg_stroke = stroke(c.border);
            widgets.inactive.corner_radius = egui::CornerRadius::same(6);
            widgets.hovered.weak_bg_fill = c.background;
            widgets.hovered.bg_stroke = stroke(Variant::Primary.color());
            widgets.hovered.corner_radius = egui::CornerRadius::same(6);
            widgets.open.corner_radius = egui::CornerRadius::same(6);

            egui::ComboBox::from_id_salt(id)
                .selected_text(RichText::new(selected_text).color(c.text))
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for (value, text) in options {
                        if ui.selectable_label(value == selected, *text).clicked() {
                            if value != selected {
                                *selected = value.clone();
                                changed = true;
                            }
                        }
                    }
                });
        });
    });
    changed
}
