use crate::views::components::button::close_button;
use crate::views::components::common::{colors, set_state, state};
use eframe::egui::{self, Color32, RichText};

#[derive(Clone, Copy)]
pub enum ModalSize {
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl ModalSize {
    fn width(self) -> f32 {
        match self {
            ModalSize::Small => 300.0,
            ModalSize::Medium => 500.0,
            ModalSize::Large => 800.0,
            ModalSize::ExtraLarge => 1140.0,
        }
    }
}

pub fn modal<R>(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    open: &mut bool,
    size: ModalSize,
    body: impl FnOnce(&mut egui::Ui) -> R,
    footer: impl FnOnce(&mut egui::Ui),
) -> Option<R> {
    if !*open {
        return None;
    }
    let screen = ctx.content_rect();
    let result = Modal::new(id, title)
        .width(size.width())
        .scroll(false)
        .show(ctx, |ui| {
            let result = egui::ScrollArea::vertical()
                .id_salt((id, "modal_body"))
                .max_height((screen.height() - 220.0).max(100.0))
                .auto_shrink([false, true])
                .show(ui, body)
                .inner;
            modal_footer(ui, footer);
            result
        });

    if result.dismissed {
        *open = false;
    }
    Some(result.inner)
}

pub struct ModalResult<R> {
    pub inner: R,
    /// True when the user closes the modal with the close button, Escape, or the backdrop.
    pub dismissed: bool,
}

/// Modal with a single content closure, useful when the body and footer share the same data.
pub struct Modal<'a> {
    id: &'a str,
    title: &'a str,
    width: f32,
    dismiss_on_backdrop: bool,
    closable: bool,
    compact: bool,
    scroll: bool,
}

impl<'a> Modal<'a> {
    pub fn new(id: &'a str, title: &'a str) -> Self {
        Self {
            id,
            title,
            width: 500.0,
            dismiss_on_backdrop: true,
            closable: true,
            compact: false,
            scroll: true,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn dismiss_on_backdrop(mut self, dismiss: bool) -> Self {
        self.dismiss_on_backdrop = dismiss;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn scroll(mut self, scroll: bool) -> Self {
        self.scroll = scroll;
        self
    }

    pub fn show<R>(
        self,
        ctx: &egui::Context,
        content: impl FnOnce(&mut egui::Ui) -> R,
    ) -> ModalResult<R> {
        let screen = ctx.content_rect();
        let width = self.width.min((screen.width() - 64.0).max(100.0));
        let dark = ctx.global_style().visuals.dark_mode;

        let mut surface = Color32::WHITE;
        let mut border = Color32::from_rgb(222, 226, 230);
        if dark {
            surface = Color32::from_rgb(33, 37, 41);
            border = Color32::from_rgb(73, 80, 87);
        }

        let mut margin = 20;
        if self.compact {
            margin = 14;
        }
        let frame = egui::Frame::NONE
            .fill(surface)
            .stroke(crate::views::components::common::stroke(border))
            .corner_radius(8)
            .inner_margin(egui::Margin::same(margin))
            .shadow(egui::Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: Color32::from_black_alpha(60),
            });

        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique(self.id))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(128))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.title)
                            .size(20.0)
                            .strong()
                            .color(colors(ui).text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(self.closable, |ui| {
                            if close_button(ui).clicked() {
                                close = true;
                            }
                        });
                    });
                });
                if self.compact {
                    ui.add_space(2.0);
                } else {
                    ui.add_space(8.0);
                }
                ui.separator();
                if self.compact {
                    ui.add_space(2.0);
                } else {
                    ui.add_space(8.0);
                }

                if self.scroll {
                    egui::ScrollArea::vertical()
                        .id_salt((self.id, "modal_content"))
                        .max_height((screen.height() - 150.0).max(100.0))
                        .auto_shrink([false, true])
                        .show(ui, content)
                        .inner
                } else {
                    content(ui)
                }
            });

        let ctx = &response.response.ctx;
        let escape = response.is_top_modal
            && !response.any_popup_open
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let backdrop = self.dismiss_on_backdrop && response.backdrop_response.clicked();
        let requested = response.response.should_close();

        ModalResult {
            inner: response.inner,
            dismissed: self.closable && (close || escape || backdrop || requested),
        }
    }
}

/// Right-aligned footer. Buttons appear in the same order as they are added.
pub fn modal_footer(ui: &mut egui::Ui, footer: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);
    modal_actions(ui, "footer", footer);
}

/// Right-aligned group of buttons without a separator.
pub fn modal_actions(ui: &mut egui::Ui, id: &str, actions: impl FnOnce(&mut egui::Ui)) {
    let footer_id = ui.make_persistent_id(("modal_actions", id));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let previous_width = state(ui.ctx(), footer_id, 0.0_f32);
        let offset = (ui.available_width() - previous_width).max(0.0);
        ui.add_space(offset);
        let footer_response = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            actions(ui);
        });
        let current_width = footer_response.response.rect.width();
        if (current_width - previous_width).abs() > 0.5 {
            set_state(ui.ctx(), footer_id, current_width);
            ui.ctx().request_repaint();
        }
    });
}
