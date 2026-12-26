use crate::views::components::button::close_button;
use crate::views::components::common::{colors, stroke};
use eframe::egui::{self, Color32, RichText};

#[derive(Clone, Copy)]
pub enum OffcanvasSide {
    Left,
    Right,
}

pub fn offcanvas<R>(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    open: &mut bool,
    side: OffcanvasSide,
    width: f32,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    if !*open {
        return None;
    }
    let screen = ctx.content_rect();
    let width = width.min(screen.width()).max(100.0);
    let modal_id = egui::Id::unique(id);
    let mut anchor = egui::Align2::LEFT_TOP;
    if let OffcanvasSide::Right = side {
        anchor = egui::Align2::RIGHT_TOP;
    }
    let area = egui::Modal::default_area(modal_id).anchor(anchor, egui::Vec2::ZERO);
    let mut close = false;

    let response = egui::Modal::new(modal_id)
        .area(area)
        .frame(egui::Frame::NONE)
        .backdrop_color(Color32::from_black_alpha(128))
        .show(ctx, |ui| {
            let c = colors(ui);
            egui::Frame::NONE
                .fill(c.surface)
                .stroke(stroke(c.border))
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width((width - 42.0).max(50.0));
                    ui.set_min_height((screen.height() - 42.0).max(50.0));
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(title).size(20.0).strong().color(c.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if close_button(ui).clicked() {
                                close = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt(format!("{id}_offcanvas_body"))
                        .max_height((screen.height() - 120.0).max(50.0))
                        .auto_shrink([false, true])
                        .show(ui, body)
                        .inner
                })
                .inner
        });

    if close || response.should_close() {
        *open = false;
    }
    Some(response.inner)
}
