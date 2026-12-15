use eframe::egui;

use crate::app::states::home_state::HomeState;
use crate::views::components::widgets::{metric_row, section_card};

pub fn metrics_panel(ui: &mut egui::Ui, state: &mut HomeState) {
    let p = state.palette();
    let t = state.t();
    let lang = state.language;
    section_card(ui, &p, &t.metrics, |ui| {
        for m in state.visible_metrics() {
            let selected = state.active == m;
            let (val, unit) = state.metric_value(m);
            if metric_row(ui, &p, m.group(), m.label(lang), selected, val, unit) {
                state.active = m;
            }
        }
    });
}
