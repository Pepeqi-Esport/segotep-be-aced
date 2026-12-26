use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::common::{Variant, colors};
use eframe::egui::{self, Color32, RichText};

pub struct Slide<'a> {
    pub texture: &'a egui::TextureHandle,
    pub caption: &'a str,
}

/// Manual carousel. Returns true when the selected slide changes.
pub fn carousel(ui: &mut egui::Ui, slides: &[Slide<'_>], active: &mut usize, height: f32) -> bool {
    if slides.is_empty() {
        ui.label(RichText::new("No images").color(colors(ui).muted));
        return false;
    }
    let previous = *active;
    if *active >= slides.len() {
        *active = 0;
    }

    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height.max(40.0)),
        egui::Sense::hover(),
    );
    ui.painter().rect_filled(rect, 8, colors(ui).subtle);
    let slide = &slides[*active];
    let size = slide.texture.size_vec2();
    if size.x > 0.0 && size.y > 0.0 {
        let scale = (rect.width() / size.x).min(rect.height() / size.y);
        let image_rect = egui::Rect::from_center_size(rect.center(), size * scale);
        ui.painter().image(
            slide.texture.id(),
            image_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if Button::new("<")
            .variant(Variant::Secondary)
            .outline()
            .size(ButtonSize::Small)
            .enabled(slides.len() > 1)
            .show(ui)
            .clicked()
        {
            if *active == 0 {
                *active = slides.len() - 1;
            } else {
                *active -= 1;
            }
        }
        ui.label(format!(
            "{}  ({}/{})",
            slides[*active].caption,
            *active + 1,
            slides.len()
        ));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if Button::new(">")
                .variant(Variant::Secondary)
                .outline()
                .size(ButtonSize::Small)
                .enabled(slides.len() > 1)
                .show(ui)
                .clicked()
            {
                *active = (*active + 1) % slides.len();
            }
        });
    });
    previous != *active
}
