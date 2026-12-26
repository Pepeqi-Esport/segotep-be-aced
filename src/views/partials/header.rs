use eframe::egui::{self, Align, Layout, RichText, Sense, TextureHandle, Vec2};

use crate::app::services::update_service::current_version;
use crate::app::states::home_state::HomeState;
use crate::app::utils::locale::i18n::Language;
use crate::app::utils::ui::theme::AppTheme;
use crate::views::components::badge::subtle_badge;
use crate::views::components::common::{Variant, colors};
use crate::views::components::form::select::select;

pub fn app_header(ui: &mut egui::Ui, state: &mut HomeState, logo: &TextureHandle) {
    let c = colors(ui);
    let t = state.t();

    // Move the controls to a second row when the window is too narrow.
    let narrow = ui.available_width() < 660.0;

    ui.horizontal(|ui| {
        ui.add(
            egui::Image::from_texture(egui::load::SizedTexture::new(
                logo.id(),
                Vec2::splat(48.0),
            ))
            .sense(Sense::hover()),
        );
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(
                RichText::new("Segotep BeAced")
                    .size(24.0)
                    .strong()
                    .color(c.text),
            );
            ui.label(RichText::new(&t.app_subtitle).size(13.0).color(c.muted));
        });

        if !narrow {
            header_controls(ui, state);
        }
    });

    if narrow {
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), 36.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_height(36.0);
                header_controls(ui, state);
            },
        );
    }
}

fn header_controls(ui: &mut egui::Ui, state: &mut HomeState) {
    let c = colors(ui);
    // right_to_left: Connected → Language → Theme → Version
    // (visual L→R: Version, Theme, Language, Connected)
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        connection_status(ui, state);
        language_selector(ui, state);
        theme_selector(ui, state);
        ui.label(
            RichText::new(format!("v{}", current_version()))
                .size(13.0)
                .color(c.muted),
        );
    });
}

fn connection_status(ui: &mut egui::Ui, state: &HomeState) {
    let t = state.t();
    if state.device.is_some() {
        subtle_badge(ui, &t.connected, Variant::Success);
    } else {
        subtle_badge(ui, &t.device_offline, Variant::Warning);
    }
}

fn language_selector(ui: &mut egui::Ui, state: &mut HomeState) {
    let mut selected = state.language;
    let mut options = Vec::new();
    for lang in Language::ALL {
        options.push((lang, lang.label()));
    }

    ui.allocate_ui_with_layout(
        Vec2::new(112.0, 36.0),
        Layout::top_down(Align::Min),
        |ui| {
            ui.set_width(112.0);
            select(ui, "header_language", "", &mut selected, &options);
        },
    );
    if selected != state.language {
        state.set_language(selected);
    }
}

fn theme_selector(ui: &mut egui::Ui, state: &mut HomeState) {
    let mut selected = state.theme;
    let mut options = Vec::new();
    for theme in AppTheme::ALL {
        options.push((theme, theme.label(state.language)));
    }

    ui.allocate_ui_with_layout(
        Vec2::new(104.0, 36.0),
        Layout::top_down(Align::Min),
        |ui| {
            ui.set_width(104.0);
            select(ui, "header_theme", "", &mut selected, &options);
        },
    );
    if selected != state.theme {
        state.set_theme(ui.ctx(), selected);
    }
}
