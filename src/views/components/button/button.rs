use crate::views::components::common::{Variant, accent_text, colors, mix, stroke};
use eframe::egui::{self, Color32, RichText, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    Medium,
    Large,
}

pub struct Button<'a> {
    text: &'a str,
    variant: Variant,
    size: ButtonSize,
    outline: bool,
    link: bool,
    enabled: bool,
    loading: bool,
    full_width: bool,
    dropdown: bool,
    width: Option<f32>,
    compact: Option<(f32, f32)>,
}

impl<'a> Button<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            variant: Variant::Primary,
            size: ButtonSize::Medium,
            outline: false,
            link: false,
            enabled: true,
            loading: false,
            full_width: false,
            dropdown: false,
            width: None,
            compact: None,
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    pub fn link(mut self) -> Self {
        self.link = true;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn compact(mut self, padding: f32, font_size: f32) -> Self {
        self.compact = Some((padding, font_size));
        self
    }

    pub fn dropdown(mut self) -> Self {
        self.dropdown = true;
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let (height, mut padding, mut font_size) = match self.size {
            ButtonSize::Small => (30.0, 10.0, 13.0),
            ButtonSize::Medium => (36.0, 14.0, 14.0),
            ButtonSize::Large => (44.0, 20.0, 18.0),
        };
        if let Some(width) = self.width {
            if width < 100.0 {
                padding = 4.0;
            }
        }
        if let Some((compact_padding, compact_font_size)) = self.compact {
            padding = compact_padding;
            font_size = compact_font_size;
        }
        let c = colors(ui);
        let base = self.variant.color();
        let accent = accent_text(ui, self.variant);

        let mut fill = base;
        let mut border = base;
        let mut text = self.variant.text_color();
        let mut hover_fill = mix(base, Color32::BLACK, 0.15);

        if self.outline {
            fill = Color32::TRANSPARENT;
            border = accent;
            text = accent;
            hover_fill = base;
        } else if self.link {
            fill = Color32::TRANSPARENT;
            border = Color32::TRANSPARENT;
            text = accent;
            hover_fill = Color32::TRANSPARENT;
        } else if self.variant == Variant::Light {
            hover_fill = mix(base, Color32::BLACK, 0.08);
        }

        let hover_text = if self.outline {
            self.variant.text_color()
        } else if self.link {
            mix(accent, c.text, 0.25)
        } else {
            text
        };

        ui.scope(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(padding, 4.0);
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.bg_fill = fill;
            widgets.inactive.weak_bg_fill = fill;
            widgets.inactive.bg_stroke = stroke(border);
            widgets.inactive.fg_stroke = stroke(text);
            widgets.inactive.corner_radius = egui::CornerRadius::same(6);

            widgets.hovered.bg_fill = hover_fill;
            widgets.hovered.weak_bg_fill = hover_fill;
            widgets.hovered.fg_stroke = stroke(hover_text);
            widgets.hovered.corner_radius = egui::CornerRadius::same(6);
            widgets.active.bg_fill = hover_fill;
            widgets.active.weak_bg_fill = hover_fill;
            widgets.active.fg_stroke = stroke(hover_text);
            widgets.active.corner_radius = egui::CornerRadius::same(6);
            if self.link {
                widgets.hovered.bg_stroke = stroke(Color32::TRANSPARENT);
                widgets.active.bg_stroke = stroke(Color32::TRANSPARENT);
            } else {
                widgets.hovered.bg_stroke = stroke(border);
                widgets.active.bg_stroke = stroke(Variant::Primary.color());
            }

            let mut label = RichText::new(self.text).size(font_size);
            if self.dropdown {
                label = RichText::new(format!("{}     ", self.text)).size(font_size);
            }
            if self.link {
                label = label.underline();
            }
            let mut size = Vec2::new(0.0, height);
            if self.full_width {
                size.x = ui.available_width();
            }
            if let Some(width) = self.width {
                size.x = width;
            }

            let mut widget = egui::Button::new(label).min_size(size);
            if self.width.is_some() {
                widget = widget.truncate();
            }
            let button = if self.loading {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(16.0).color(accent));
                    ui.add_enabled(false, widget)
                })
                .inner
            } else {
                ui.add_enabled(self.enabled, widget)
            };

            if self.dropdown {
                let mut arrow_color = text;
                if button.hovered() {
                    arrow_color = hover_text;
                }
                let center =
                    egui::pos2(button.rect.right() - padding - 3.0, button.rect.center().y);
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![
                        center + egui::vec2(-4.0, -2.0),
                        center + egui::vec2(4.0, -2.0),
                        center + egui::vec2(0.0, 3.0),
                    ],
                    arrow_color,
                    egui::Stroke::NONE,
                ));
            }

            if button.enabled() {
                button.on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                button
            }
        })
        .inner
    }
}

pub fn button(ui: &mut egui::Ui, text: &str, variant: Variant) -> egui::Response {
    Button::new(text).variant(variant).show(ui)
}
