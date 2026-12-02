//! Theme / language persistence / system-theme sync for [`HomePage`].

use eframe::egui;

use crate::utils::i18n::{Language, Texts};
use crate::utils::theme::{apply_theme, AppTheme, Palette};
use crate::views::pages::HomePage;

impl HomePage {
    pub(crate) fn set_theme(&mut self, ctx: &egui::Context, theme: AppTheme) {
        self.theme = theme;
        self.cfg.theme = theme;
        self.palette = apply_theme(ctx, theme);
        self.resolved_dark = self.palette.dark;
        let t = self.t();
        match self.cfg.save(&self.config_path) {
            Ok(()) => {
                self.status = Texts::with_theme(t.theme_saved, theme.label(self.language));
            }
            Err(err) => {
                self.status = Texts::with_error(t.theme_save_failed, &err.to_string());
            }
        }
    }

    pub(crate) fn set_language(&mut self, language: Language) {
        self.language = language;
        self.cfg.language = language;
        let t = self.t();
        if let Err(err) = self.cfg.save(&self.config_path) {
            self.status = Texts::with_error(t.language_save_failed, &err.to_string());
        }
    }

    pub(crate) fn sync_system_theme(&mut self, ctx: &egui::Context) {
        if self.theme != AppTheme::System {
            return;
        }
        let next = Palette::resolve(AppTheme::System, ctx);
        if next.dark != self.resolved_dark {
            self.palette = apply_theme(ctx, AppTheme::System);
            self.resolved_dark = self.palette.dark;
        }
    }
}
