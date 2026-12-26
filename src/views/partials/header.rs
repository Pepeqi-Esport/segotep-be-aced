use eframe::egui::{
    self, Align, ComboBox, CornerRadius, Frame, Layout, Margin, RichText, Sense, TextureHandle,
    Vec2,
};

use crate::app::services::update_service::current_version;
use crate::app::states::home_state::HomeState;
use crate::app::utils::locale::i18n::Language;
use crate::app::utils::ui::theme::{AppTheme, Palette};

pub fn app_header(ui: &mut egui::Ui, state: &mut HomeState, logo: &TextureHandle) {
    let p = state.palette();
    let t = state.t();
    ui.horizontal(|ui| {
        ui.add(
            egui::Image::from_texture(egui::load::SizedTexture::new(
                logo.id(),
                Vec2::splat(56.0),
            ))
            .sense(Sense::hover()),
        );
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.add_space(6.0);
            ui.label(
                RichText::new("Segotep BeAced")
                    .size(26.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(
                RichText::new(&t.app_subtitle)
                    .size(13.0)
                    .color(p.muted),
            );
        });

        // right_to_left: Connected → Language → Theme → Version
        // (visual L→R: Version, Theme, Language, Connected)
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            connection_status(ui, state);
            ui.add_space(8.0);
            language_selector(ui, state);
            ui.add_space(6.0);
            theme_selector(ui, state);
            ui.add_space(6.0);
            version_label(ui, p);
        });
    });
}

fn version_label(ui: &mut egui::Ui, p: Palette) {
    ui.label(
        RichText::new(format!("v{}", current_version()))
            .size(12.5)
            .color(p.muted),
    );
}

fn connection_status(ui: &mut egui::Ui, state: &HomeState) {
    let p = state.palette();
    let t = state.t();
    let connected = state.device.is_some();
    let (dot, label, bg) = if connected {
        (p.ok, t.connected.as_str(), p.ok_bg)
    } else {
        (p.warn, t.device_offline.as_str(), p.warn_bg)
    };
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.0, dot);
                ui.label(RichText::new(label).size(12.0).color(p.text));
            });
        });
}

fn language_selector(ui: &mut egui::Ui, state: &mut HomeState) {
    let p = state.palette();
    let mut selected = state.language;
    ComboBox::from_id_salt("header_language")
        .selected_text(RichText::new(selected.label()).size(12.5).color(p.text))
        .width(96.0)
        .show_ui(ui, |ui| {
            for lang in Language::ALL {
                ui.selectable_value(&mut selected, lang, lang.label());
            }
        });
    if selected != state.language {
        state.set_language(selected);
    }
}

fn theme_selector(ui: &mut egui::Ui, state: &mut HomeState) {
    let p = state.palette();
    let mut selected = state.theme;
    ComboBox::from_id_salt("header_theme")
        .selected_text(
            RichText::new(selected.label(state.language))
                .size(12.5)
                .color(p.text),
        )
        .width(88.0)
        .show_ui(ui, |ui| {
            for pref in AppTheme::ALL {
                ui.selectable_value(&mut selected, pref, pref.label(state.language));
            }
        });
    if selected != state.theme {
        state.set_theme(ui.ctx(), selected);
    }
}
