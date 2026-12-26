use eframe::egui::{self, Color32, RichText, Stroke};

use crate::app::helpers::autostart_helper;
use crate::app::states::home_state::HomeState;
use crate::app::utils::locale::i18n::Texts;
use crate::views::components::widgets::{section_card, toggle_row};

pub fn settings_panel(ui: &mut egui::Ui, state: &mut HomeState) {
    let p = state.palette();
    let t = state.t();
    section_card(ui, &p, &t.settings, |ui| {
        let prev_screen = state.screen_on;
        toggle_row(ui, &p, &t.display_on, &mut state.screen_on);
        if state.screen_on != prev_screen {
            state.push_hid();
        }

        ui.add_space(8.0);
        let mut auto = state.self_starting;
        let before = auto;
        toggle_row(ui, &p, &t.launch_on_startup, &mut auto);
        if auto != before {
            match autostart_helper::set_enabled(auto) {
                Ok(()) => {
                    state.self_starting = auto;
                    if auto {
                        state.status = t.autostart_enabled.clone();
                    } else {
                        state.status = t.autostart_disabled.clone();
                    }
                }
                Err(err) => {
                    state.status = Texts::with_error(&t.autostart_failed, &err.to_string());
                    state.self_starting = autostart_helper::is_enabled();
                }
            }
        }

        ui.add_space(12.0);
        ui.label(RichText::new(&t.tray_hint).size(11.0).color(p.muted));

        ui.add_space(10.0);
        let update_label = if state.update_busy {
            t.checking_for_updates.as_str()
        } else {
            t.check_for_updates.as_str()
        };
        if ui
            .add_enabled(
                !state.update_busy,
                egui::Button::new(RichText::new(update_label).size(13.0).color(p.accent))
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0_f32, p.border)),
            )
            .clicked()
        {
            state.request_check_update(false);
        }

        ui.add_space(8.0);
        let quitting = state.quit_fully;
        let label = if quitting {
            t.shutting_down.as_str()
        } else {
            t.quit_completely.as_str()
        };
        if ui
            .add_enabled(
                !quitting,
                egui::Button::new(RichText::new(label).size(13.0).color(p.accent))
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0_f32, p.border)),
            )
            .clicked()
        {
            state.begin_quit();
        }
    });
}
