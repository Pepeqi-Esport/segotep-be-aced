use eframe::egui::{self, Frame, Margin, RichText};

use crate::app::states::home_state::HomeState;
use crate::views::components::alert::alert;
use crate::views::components::common::{Variant, colors};
use crate::views::components::modal::{Modal, ModalSize};
use crate::views::components::spinner::spinner;
use crate::views::partials::{
    header::app_header, metrics::metrics_panel, settings::settings_panel,
    update_banner::update_banner,
};

pub fn main_layout(ui: &mut egui::Ui, state: &mut HomeState) {
    let c = colors(ui);
    let background = if ui.visuals().dark_mode {
        egui::Color32::from_rgb(24, 26, 28)
    } else {
        c.subtle
    };

    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(background).inner_margin(Margin::same(24)))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(12.0, 10.0);
                    let logo = state.logo.clone();
                    app_header(ui, state, &logo);
                    ui.add_space(20.0);
                    update_banner(ui, state);

                    // Give Settings more room when its two action buttons need it.
                    let gap = 20.0;
                    let total = ui.available_width() - gap;
                    let mut right_width = total * 0.5;
                    let needed =
                        crate::views::partials::settings::settings_buttons_width(ui, state);
                    if needed > right_width {
                        let metrics_min =
                            crate::views::partials::metrics::metrics_min_width(ui, state);
                        let max_right = (total - metrics_min).max(total * 0.5);
                        right_width = needed.min(max_right);
                    }
                    let left_width = total - right_width;

                    let top_left = ui.cursor().min;
                    let bottom = ui.max_rect().bottom();
                    let left_rect = egui::Rect::from_min_max(
                        top_left,
                        egui::pos2(top_left.x + left_width, bottom),
                    );
                    let right_rect = egui::Rect::from_min_max(
                        egui::pos2(top_left.x + left_width + gap, top_left.y),
                        egui::pos2(top_left.x + total, bottom),
                    );

                    let mut left = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt("metrics_column")
                            .max_rect(left_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    left.set_width(left_width);
                    metrics_panel(&mut left, state);

                    let mut right = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt("settings_column")
                            .max_rect(right_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    right.set_width(right_width);
                    settings_panel(&mut right, state);

                    let height = left.min_rect().height().max(right.min_rect().height());
                    ui.allocate_rect(
                        egui::Rect::from_min_size(top_left, egui::vec2(total + gap, height)),
                        egui::Sense::hover(),
                    );

                    if !state.status.is_empty() {
                        ui.add_space(16.0);
                        if state.device_error.is_some() {
                            if alert(ui, Variant::Danger, "", &state.status, true) {
                                state.status.clear();
                            }
                        } else {
                            ui.label(
                                RichText::new(&state.status)
                                    .size(13.0)
                                    .color(colors(ui).muted),
                            );
                        }
                    }
                });
        });

    if state.quit_fully {
        let t = state.t();
        Modal::new("quit_modal", &t.shutting_down)
            .size(ModalSize::Small)
            .closable(false)
            .dismiss_on_backdrop(false)
            .show(ui.ctx(), |ui| {
                ui.vertical_centered(|ui| {
                    spinner(ui, Variant::Primary, 32.0);
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(&t.stopping_sensors)
                            .size(13.0)
                            .color(colors(ui).muted),
                    );
                });
            });
        state.quit_ui_frames = state.quit_ui_frames.saturating_add(1);
        if state.quit_since.is_none() {
            state.quit_since = Some(std::time::Instant::now());
        }
    }
}
