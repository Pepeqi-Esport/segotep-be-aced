use eframe::egui::{self, Color32, RichText, Stroke, Vec2};

use crate::app::helpers::autostart_helper;
use crate::app::utils::i18n::Texts;
use crate::views::components::widgets::{section_card, toggle_row};
use crate::views::pages::HomePage;

pub fn settings_panel(ui: &mut egui::Ui, page: &mut HomePage) {
    let p = page.palette();
    let t = page.t();
    section_card(ui, &p, t.settings, |ui| {
        // Metrics above can leave little vertical room — keep Settings scrollable.
        egui::ScrollArea::vertical()
            .max_height(280.0)
            .show(ui, |ui| {
                let prev_screen = page.screen_on;
                toggle_row(ui, &p, t.display_on, &mut page.screen_on);
                if page.screen_on != prev_screen {
                    page.push_hid();
                }

                ui.add_space(8.0);
                let mut auto = page.self_starting;
                let before = auto;
                toggle_row(ui, &p, t.launch_on_startup, &mut auto);
                if auto != before {
                    match autostart_helper::set_enabled(auto) {
                        Ok(()) => {
                            page.self_starting = auto;
                            page.status = if auto {
                                t.autostart_enabled.into()
                            } else {
                                t.autostart_disabled.into()
                            };
                        }
                        Err(err) => {
                            page.status = Texts::with_error(t.autostart_failed, &err.to_string());
                            page.self_starting = autostart_helper::is_enabled();
                        }
                    }
                }

                ui.add_space(12.0);
                ui.label(
                    RichText::new(t.tray_hint)
                        .size(11.0)
                        .color(p.muted),
                );

                ui.add_space(10.0);
                let update_label = if page.update_busy {
                    t.checking_for_updates
                } else {
                    t.check_for_updates
                };
                if ui
                    .add_enabled(
                        !page.update_busy,
                        egui::Button::new(RichText::new(update_label).size(13.0).color(p.accent))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .min_size(Vec2::new(ui.available_width(), 34.0)),
                    )
                    .clicked()
                {
                    page.request_check_update(false);
                }

                ui.add_space(8.0);
                let quitting = page.quit_fully;
                let label = if quitting {
                    t.shutting_down
                } else {
                    t.quit_completely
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
                    page.begin_quit();
                }
            });
    });

    ui.add_space(8.0);
    ui.label(
        RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
            .size(11.0)
            .color(p.muted),
    );
}
