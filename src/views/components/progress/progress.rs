use crate::views::components::common::{colors, Variant};
use eframe::egui;

pub fn progress(
    ui: &mut egui::Ui,
    fraction: f32,
    variant: Variant,
    show_text: bool,
) -> egui::Response {
    let fraction = safe_fraction(fraction);
    ui.scope(|ui| {
        ui.visuals_mut().extreme_bg_color = colors(ui).border;
        let mut bar = egui::ProgressBar::new(fraction)
            .fill(variant.color())
            .desired_width(ui.available_width())
            .corner_radius(6);
        if show_text {
            bar = bar.desired_height(20.0).show_percentage();
        } else {
            bar = bar.desired_height(8.0);
        }
        ui.add(bar)
    })
    .inner
}

pub fn stacked_progress(ui: &mut egui::Ui, segments: &[(f32, Variant)]) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 6, colors(ui).border);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let mut left = rect.left();
    for (fraction, variant) in segments {
        let right = (left + rect.width() * safe_fraction(*fraction)).min(rect.right());
        let segment = egui::Rect::from_min_max(
            egui::pos2(left, rect.top()),
            egui::pos2(right, rect.bottom()),
        );
        painter.rect_filled(segment, 0, variant.color());
        left = right;
    }
    response
}

fn safe_fraction(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
