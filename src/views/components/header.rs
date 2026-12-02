use eframe::egui::{
    self, Align, ComboBox, CornerRadius, Frame, Layout, Margin, RichText, Sense, TextureHandle,
    Vec2,
};

use crate::app::utils::i18n::Language;
use crate::app::utils::theme::AppTheme;
use crate::views::pages::HomePage;

pub fn app_header(ui: &mut egui::Ui, page: &mut HomePage, logo: &TextureHandle) {
    let p = page.palette();
    let t = page.t();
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
                RichText::new(t.app_subtitle)
                    .size(13.0)
                    .color(p.muted),
            );
        });

        // right_to_left: Connected → Language → Theme (visual L→R: Theme, Language, Connected)
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            connection_status(ui, page);
            ui.add_space(8.0);
            language_selector(ui, page);
            ui.add_space(6.0);
            theme_selector(ui, page);
        });
    });
}

fn connection_status(ui: &mut egui::Ui, page: &HomePage) {
    let p = page.palette();
    let t = page.t();
    let connected = page.device.is_some();
    let (dot, label) = if connected {
        (p.ok, t.connected)
    } else {
        (p.warn, t.device_offline)
    };
    Frame::NONE
        .fill(if connected { p.ok_bg } else { p.warn_bg })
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

fn language_selector(ui: &mut egui::Ui, page: &mut HomePage) {
    let p = page.palette();
    let mut selected = page.language;
    ComboBox::from_id_salt("header_language")
        .selected_text(RichText::new(selected.label()).size(12.5).color(p.text))
        .width(96.0)
        .show_ui(ui, |ui| {
            for lang in Language::ALL {
                ui.selectable_value(&mut selected, lang, lang.label());
            }
        });
    if selected != page.language {
        page.set_language(selected);
    }
}

fn theme_selector(ui: &mut egui::Ui, page: &mut HomePage) {
    let p = page.palette();
    let mut selected = page.theme;
    ComboBox::from_id_salt("header_theme")
        .selected_text(
            RichText::new(selected.label(page.language))
                .size(12.5)
                .color(p.text),
        )
        .width(88.0)
        .show_ui(ui, |ui| {
            for pref in AppTheme::ALL {
                ui.selectable_value(&mut selected, pref, pref.label(page.language));
            }
        });
    if selected != page.theme {
        page.set_theme(ui.ctx(), selected);
    }
}
