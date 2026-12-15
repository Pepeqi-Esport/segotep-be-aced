use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};

use crate::app::states::home_state::HomeState;
use crate::app::utils::locale::i18n::Texts;

pub fn update_banner(ui: &mut egui::Ui, state: &mut HomeState) {
    let Some(version) = state
        .update_available
        .as_ref()
        .map(|info| info.version.clone())
    else {
        return;
    };
    let can_apply = state.can_apply_update();
    let busy = state.update_busy;
    let p = state.palette();
    let t = state.t();
    let title = Texts::with_version(&t.update_available, &version);
    let label = if busy {
        t.updating.as_str()
    } else {
        t.update.as_str()
    };

    egui::Frame::new()
        .fill(p.accent_soft)
        .stroke(Stroke::new(1.0_f32, p.accent))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .size(14.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(&t.update_ready_body)
                            .size(12.0)
                            .color(p.muted),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            can_apply,
                            egui::Button::new(
                                RichText::new(label).size(13.0).color(Color32::WHITE),
                            )
                            .fill(p.accent)
                            .min_size(Vec2::new(88.0, 30.0)),
                        )
                        .clicked()
                    {
                        state.request_apply_update();
                    }
                });
            });
        });

    ui.add_space(14.0);
}
