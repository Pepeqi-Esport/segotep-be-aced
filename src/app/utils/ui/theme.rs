//! Herd-like palette and egui visual style (light / dark / system).

use eframe::egui::{self, Color32, CornerRadius, Theme, ThemePreference, Vec2};
use serde::{Deserialize, Serialize};

use crate::app::utils::locale::i18n::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AppTheme {
    Light,
    Dark,
    #[default]
    System,
}

impl AppTheme {
    pub const ALL: [AppTheme; 3] = [AppTheme::Light, AppTheme::Dark, AppTheme::System];

    pub fn label(self, language: Language) -> &'static str {
        let t = language.t();
        match self {
            Self::Light => &t.theme_light,
            Self::Dark => &t.theme_dark,
            Self::System => &t.theme_system,
        }
    }

    pub fn to_egui(self) -> ThemePreference {
        match self {
            Self::Light => ThemePreference::Light,
            Self::Dark => ThemePreference::Dark,
            Self::System => ThemePreference::System,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub text: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub border: Color32,
    pub dark: bool,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            bg: Color32::WHITE,
            text: Color32::from_rgb(33, 37, 41),
            accent: Color32::from_rgb(13, 110, 253),
            accent_soft: Color32::from_rgb(207, 226, 255),
            border: Color32::from_rgb(222, 226, 230),
            dark: false,
        }
    }

    pub fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(33, 37, 41),
            text: Color32::from_rgb(222, 226, 230),
            accent: Color32::from_rgb(110, 168, 254),
            accent_soft: Color32::from_rgb(49, 62, 85),
            border: Color32::from_rgb(73, 80, 87),
            dark: true,
        }
    }

    pub fn resolve(preference: AppTheme, ctx: &egui::Context) -> Self {
        let theme = match preference {
            AppTheme::Light => Theme::Light,
            AppTheme::Dark => Theme::Dark,
            AppTheme::System => ctx.system_theme().unwrap_or(Theme::Light),
        };
        match theme {
            Theme::Dark => Self::dark(),
            Theme::Light => Self::light(),
        }
    }
}

/// Apply egui theme preference + our Herd palette styling.
pub fn apply_theme(ctx: &egui::Context, preference: AppTheme) -> Palette {
    ctx.set_theme(preference.to_egui());
    let palette = Palette::resolve(preference, ctx);
    apply_palette(ctx, &palette);
    palette
}

fn apply_palette(ctx: &egui::Context, palette: &Palette) {
    let theme = if palette.dark {
        Theme::Dark
    } else {
        Theme::Light
    };
    let mut style = (*ctx.style_of(theme)).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.visuals.dark_mode = palette.dark;
    style.visuals.window_fill = palette.bg;
    style.visuals.panel_fill = palette.bg;
    // Let each component choose its own text color.
    style.visuals.override_text_color = None;
    style.visuals.widgets.noninteractive.fg_stroke.color = palette.text;
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(8);
    style.visuals.widgets.noninteractive.bg_stroke.color = palette.border;
    style.visuals.widgets.inactive.bg_stroke.color = palette.border;
    style.visuals.selection.bg_fill = palette.accent_soft;
    style.visuals.selection.stroke.color = palette.accent;
    ctx.set_style_of(theme, style);
}
