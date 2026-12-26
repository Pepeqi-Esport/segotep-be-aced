use eframe::egui;

use crate::app::states::home_state::HomeState;
use crate::views::components::card::card::card;
use crate::views::components::list_group::list_group::list_group_with_row_height;

pub const METRIC_ROW_HEIGHT: f32 = 48.0;

pub fn metrics_panel(ui: &mut egui::Ui, state: &mut HomeState) {
    let t = state.t();
    let lang = state.language;
    card(ui, &t.metrics, |ui| {
        let metrics = state.visible_metrics();
        let mut values = Vec::new();
        let mut selected = None;

        for (index, m) in metrics.iter().enumerate() {
            let (val, unit) = state.metric_value(*m);
            values.push(format!("{val:.0} {unit}"));
            if state.active == *m {
                selected = Some(index);
            }
        }

        let mut rows = Vec::new();
        for (index, m) in metrics.iter().enumerate() {
            rows.push((m.label(lang), values[index].as_str()));
        }

        let clicked = list_group_with_row_height(ui, &rows, &mut selected, METRIC_ROW_HEIGHT);
        if let Some(index) = clicked {
            state.active = metrics[index];
        }
    });
}

// Minimum card width that keeps metric labels and values from overlapping.
pub fn metrics_min_width(ui: &egui::Ui, state: &HomeState) -> f32 {
    let mut minimum: f32 = 0.0;
    for m in state.visible_metrics() {
        let (val, unit) = state.metric_value(m);
        let mut value = format!("{val:.0} {unit}");
        if unit == "MHz" && val < 5000.0 {
            value = "5000 MHz".to_string();
        }
        let label_width = text_width(ui, m.label(state.language));
        let value_width = text_width(ui, &value);
        // List padding, gap between label and value, and card padding.
        let width = label_width + value_width + 32.0 + 8.0 + 2.0 + 50.0;
        if width > minimum {
            minimum = width;
        }
    }
    minimum
}

fn text_width(ui: &egui::Ui, text: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(14.0),
            egui::Color32::WHITE,
        )
        .size()
        .x
}
