use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, Stroke, vec2};

use crate::app::states::home_state::HomeState;
use crate::views::components::{
    header::app_header, metrics::metrics_panel, settings::settings_panel,
    update_banner::update_banner,
};

pub fn main_layout(ui: &mut egui::Ui, state: &mut HomeState) {
    let p = state.palette();
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(p.bg).inner_margin(Margin::same(20)))
        .show(ui, |ui| {
            let logo = state.logo.clone();
            app_header(ui, state, &logo);
            ui.add_space(16.0);
            update_banner(ui, state);

            ui.columns(2, |cols| {
                let (left, right) = cols.split_at_mut(1);
                left[0].vertical(|ui| {
                    metrics_panel(ui, state);
                });
                right[0].vertical(|ui| {
                    settings_panel(ui, state);
                });
            });

            if !state.status.is_empty() {
                ui.add_space(12.0);
                ui.label(RichText::new(&state.status).size(12.0).color(p.muted));
            }
        });

    if state.quit_fully {
        let p = state.palette();
        let t = state.t();
        egui::Modal::new(egui::Id::unique("quit_modal"))
            .backdrop_color(Color32::from_black_alpha(160))
            .frame(
                Frame::NONE
                    .fill(p.card)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(28, 24)),
            )
            .show(ui.ctx(), |ui| {
                ui.set_min_size(vec2(280.0, 110.0));
                ui.vertical_centered(|ui| {
                    ui.add(egui::Spinner::new().size(32.0).color(p.accent));
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(&t.shutting_down)
                            .size(16.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&t.stopping_sensors)
                            .size(12.0)
                            .color(p.muted),
                    );
                });
            });
        state.quit_ui_frames = state.quit_ui_frames.saturating_add(1);
        if state.quit_since.is_none() {
            state.quit_since = Some(std::time::Instant::now());
        }
    }
}
