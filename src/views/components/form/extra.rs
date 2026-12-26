use crate::views::components::button::Button;
use crate::views::components::common::{Variant, colors};
use crate::views::components::form::Input;
use eframe::egui::{self, RichText};
use std::ops::RangeInclusive;
use std::path::PathBuf;

pub fn number(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    range: RangeInclusive<f64>,
) -> egui::Response {
    ui.vertical(|ui| {
        field_label(ui, label);
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = 36.0;
            ui.add(egui::DragValue::new(value).range(range).speed(1.0))
        })
        .inner
    })
    .inner
}

pub fn range(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
) -> egui::Response {
    ui.vertical(|ui| {
        field_label(ui, label);
        ui.scope(|ui| {
            ui.visuals_mut().selection.bg_fill = Variant::Primary.color();
            ui.spacing_mut().slider_width = ui.available_width().min(300.0).max(60.0);
            ui.add(egui::Slider::new(value, range))
        })
        .inner
    })
    .inner
}

pub fn color(ui: &mut egui::Ui, label: &str, value: &mut egui::Color32) -> egui::Response {
    ui.vertical(|ui| {
        field_label(ui, label);
        ui.color_edit_button_srgba(value)
    })
    .inner
}

pub fn date(ui: &mut egui::Ui, label: &str, value: &mut String) -> egui::Response {
    let valid = value.is_empty() || chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok();
    let mut input = Input::new(value).label(label).hint("YYYY-MM-DD");
    if !valid {
        input = input.error(Some("Use the format YYYY-MM-DD."));
    }
    input.show(ui)
}

pub fn file(ui: &mut egui::Ui, label: &str, selected: &mut Vec<PathBuf>, multiple: bool) -> bool {
    let mut changed = false;
    ui.vertical(|ui| {
        field_label(ui, label);
        ui.horizontal(|ui| {
            if Button::new("Choose file")
                .variant(Variant::Secondary)
                .outline()
                .show(ui)
                .clicked()
            {
                let dialog = rfd::FileDialog::new();
                if multiple {
                    if let Some(files) = dialog.pick_files() {
                        *selected = files;
                        changed = true;
                    }
                } else if let Some(file) = dialog.pick_file() {
                    *selected = vec![file];
                    changed = true;
                }
            }

            let text = if selected.is_empty() {
                "No file selected".to_string()
            } else if selected.len() == 1 {
                selected[0]
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            } else {
                format!("{} files selected", selected.len())
            };
            ui.label(RichText::new(text).color(colors(ui).muted));
        });
    });
    changed
}

pub fn row<R>(ui: &mut egui::Ui, count: usize, contents: impl FnOnce(&mut [egui::Ui]) -> R) -> R {
    ui.columns(count.max(1), contents)
}

fn field_label(ui: &mut egui::Ui, label: &str) {
    if !label.is_empty() {
        ui.label(RichText::new(label).size(14.0).color(colors(ui).text));
        ui.add_space(4.0);
    }
}
