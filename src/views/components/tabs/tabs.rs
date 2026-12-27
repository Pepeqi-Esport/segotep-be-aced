use crate::views::components::common::{accent_text, colors, mix, stroke, Variant};
use eframe::egui::{self, Color32, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabStyle {
    Tabs,
    Pills,
    Underline,
}

/// Returns true when the active tab changes.
pub fn tabs(ui: &mut egui::Ui, items: &[&str], active: &mut usize, style: TabStyle) -> bool {
    show_tabs(ui, items, active, style, false)
}

/// Smaller tabs displayed on a single line, for toolbars and footers.
pub fn compact_tabs(
    ui: &mut egui::Ui,
    items: &[&str],
    active: &mut usize,
    style: TabStyle,
) -> bool {
    show_tabs(ui, items, active, style, true)
}

fn show_tabs(
    ui: &mut egui::Ui,
    items: &[&str],
    active: &mut usize,
    style: TabStyle,
    compact: bool,
) -> bool {
    let c = colors(ui);
    let mut changed = false;
    let mut content = |ui: &mut egui::Ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
        for (index, item) in items.iter().enumerate() {
            let selected = *active == index;
            let mut font_size = 14.0;
            let mut height = 34.0;
            let mut padding = 24.0;
            if compact {
                font_size = 12.5;
                height = 28.0;
                padding = 16.0;
            }
            let galley = ui.painter().layout_no_wrap(
                item.to_string(),
                egui::FontId::proportional(font_size),
                c.text,
            );
            let size = egui::vec2(galley.size().x + padding, height);
            let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
            let mut text_color = accent_text(ui, Variant::Primary);

            match style {
                TabStyle::Tabs => {
                    if selected {
                        ui.painter().rect_filled(rect, 6, c.surface);
                        ui.painter().rect_stroke(
                            rect,
                            6,
                            stroke(c.border),
                            egui::StrokeKind::Inside,
                        );
                        text_color = c.text;
                    } else if response.hovered() {
                        ui.painter().rect_filled(rect, 6, c.subtle);
                    }
                }
                TabStyle::Pills => {
                    if selected {
                        ui.painter().rect_filled(rect, 6, Variant::Primary.color());
                        text_color = Color32::WHITE;
                    } else if response.hovered() {
                        ui.painter().rect_filled(
                            rect,
                            6,
                            mix(c.surface, Variant::Primary.color(), 0.1),
                        );
                    }
                }
                TabStyle::Underline => {
                    if selected {
                        text_color = c.text;
                        ui.painter().hline(
                            rect.x_range(),
                            rect.bottom() - 1.0,
                            Stroke::new(2.0_f32, Variant::Primary.color()),
                        );
                    } else {
                        text_color = c.muted;
                    }
                }
            }

            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    6,
                    stroke(Variant::Primary.color()),
                    egui::StrokeKind::Inside,
                );
            }
            let position = rect.center() - galley.size() / 2.0;
            ui.painter()
                .galley_with_override_text_color(position, galley, text_color);

            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
                && !selected
            {
                *active = index;
                changed = true;
            }
        }
    };
    if compact {
        ui.horizontal(|ui| content(ui));
    } else {
        ui.horizontal_wrapped(|ui| content(ui));
    }
    if style != TabStyle::Pills {
        let (line, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter()
            .hline(line.x_range(), line.center().y, stroke(c.border));
    }
    changed
}
