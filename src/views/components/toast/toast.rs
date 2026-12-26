use crate::views::components::button::close_button;
use crate::views::components::common::{Variant, popup};
use eframe::egui::{self, RichText};
use std::time::{Duration, Instant};

struct Toast {
    variant: Variant,
    title: String,
    message: String,
    created: Instant,
}

#[derive(Default)]
pub struct Toasts {
    items: Vec<Toast>,
}

impl Toasts {
    pub fn push(&mut self, variant: Variant, title: impl Into<String>, message: impl Into<String>) {
        self.items.push(Toast {
            variant,
            title: title.into(),
            message: message.into(),
            created: Instant::now(),
        });
        if self.items.len() > 5 {
            self.items.remove(0);
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        self.items.retain(|toast| {
            toast.variant == Variant::Danger || toast.created.elapsed() < Duration::from_secs(5)
        });
        if self.items.is_empty() {
            return;
        }

        egui::Area::new(egui::Id::unique("bootstrap_toasts"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_BOTTOM, [-16.0, -16.0])
            .show(ctx, |ui| {
                self.items.retain(|toast| {
                    let mut keep = true;
                    popup(ui)
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(300.0);
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(10.0, 10.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().circle_filled(
                                    rect.center(),
                                    5.0,
                                    toast.variant.color(),
                                );
                                ui.label(RichText::new(&toast.title).strong());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if close_button(ui).clicked() {
                                            keep = false;
                                        }
                                    },
                                );
                            });
                            ui.label(&toast.message);
                        });
                    ui.add_space(8.0);
                    keep
                });
            });
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
