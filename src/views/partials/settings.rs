use eframe::egui::{self, RichText};

use crate::app::helpers::autostart_helper;
use crate::app::states::home_state::HomeState;
use crate::app::utils::locale::i18n::Texts;
use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::card::card::card;
use crate::views::components::common::{Variant, colors};
use crate::views::components::form::choice::switch;
use crate::views::partials::metrics::METRIC_ROW_HEIGHT;

pub fn settings_panel(ui: &mut egui::Ui, state: &mut HomeState) {
    let t = state.t();
    card(ui, &t.settings, |ui| {
        // Keep the Settings card as tall as the Metrics card.
        // The metrics list has a 1px border on its top and bottom.
        let metrics_height = state.visible_metrics().len() as f32 * METRIC_ROW_HEIGHT + 2.0;
        ui.set_min_height(metrics_height);
        ui.spacing_mut().item_spacing.y = 12.0;

        let prev_screen = state.screen_on;
        setting_switch(ui, &mut state.screen_on, &t.display_on);
        if state.screen_on != prev_screen {
            state.push_hid();
        }

        let mut auto = state.self_starting;
        let before = auto;
        setting_switch(ui, &mut auto, &t.launch_on_startup);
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

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            let update_label = if state.update_busy {
                t.checking_for_updates.as_str()
            } else {
                t.check_for_updates.as_str()
            };
            let quitting = state.quit_fully;
            let label = if quitting {
                t.shutting_down.as_str()
            } else {
                t.quit_completely.as_str()
            };

            // Fit both buttons on one row, reducing padding and font size if needed.
            let available = ui.available_width() - 8.0 - 4.0;
            let text_width = text_width(ui, update_label, 14.0) + text_width(ui, label, 14.0);
            let mut font_size = 14.0;
            let mut padding = 14.0;
            if text_width + 56.0 > available {
                font_size = 13.0;
                padding = 10.0;
                let small_text = text_width * 13.0 / 14.0;
                if small_text + 40.0 > available {
                    padding = 6.0;
                    if small_text + 24.0 > available {
                        font_size = (14.0 * (available - 24.0) / text_width).max(10.0);
                    }
                }
            }

            if Button::new(update_label)
                .variant(Variant::Primary)
                .outline()
                .size(ButtonSize::Medium)
                .compact(padding, font_size)
                .enabled(!state.update_busy)
                .show(ui)
                .clicked()
            {
                state.request_check_update(false);
            }

            if Button::new(label)
                .variant(Variant::Danger)
                .outline()
                .size(ButtonSize::Medium)
                .compact(padding, font_size)
                .enabled(!quitting)
                .show(ui)
                .clicked()
            {
                state.begin_quit();
            }
        });
    });
}

fn setting_switch(ui: &mut egui::Ui, on: &mut bool, label: &str) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 36.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_height(36.0);
            ui.label(RichText::new(label).size(14.0).color(colors(ui).text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                switch(ui, on, "");
            });
        },
    );
}

fn text_width(ui: &egui::Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(size),
            colors(ui).text,
        )
        .size()
        .x
}

// Width needed to show both action buttons side by side inside the Settings card.
pub fn settings_buttons_width(ui: &egui::Ui, state: &HomeState) -> f32 {
    let t = state.t();
    let update = text_width(ui, &t.check_for_updates, 13.0)
        .max(text_width(ui, &t.checking_for_updates, 13.0));
    let quit = text_width(ui, &t.quit_completely, 13.0)
        .max(text_width(ui, &t.shutting_down, 13.0));

    // Two buttons with padding, the gap between them, and the card padding.
    update + quit + 40.0 + 8.0 + 4.0 + 50.0
}
