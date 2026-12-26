use eframe::egui;

use crate::app::states::home_state::HomeState;
use crate::app::utils::locale::i18n::Texts;
use crate::views::components::alert::alert_with_actions;
use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::common::Variant;

pub fn update_banner(ui: &mut egui::Ui, state: &mut HomeState) {
    let version = if let Some(info) = &state.update_available {
        info.version.clone()
    } else {
        return;
    };
    let can_apply = state.can_apply_update();
    let busy = state.update_busy;
    let t = state.t();
    let title = Texts::with_version(&t.update_available, &version);
    let label = if busy {
        t.updating.as_str()
    } else {
        t.update.as_str()
    };

    let mut apply = false;
    alert_with_actions(ui, Variant::Primary, &title, &t.update_ready_body, |ui| {
        if Button::new(label)
            .variant(Variant::Primary)
            .size(ButtonSize::Medium)
            .enabled(can_apply)
            .show(ui)
            .clicked()
        {
            apply = true;
        }
    });

    if apply {
        state.request_apply_update();
    }

    ui.add_space(14.0);
}
