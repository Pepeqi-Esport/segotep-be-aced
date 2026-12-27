use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::common::{colors, set_state, state, stroke, Variant};
use eframe::egui::{self, Color32, RichText, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputKind {
    Single,
    Multiline(usize),
    Password,
}

pub struct Input<'a> {
    value: &'a mut String,
    label: &'a str,
    hint: &'a str,
    help: &'a str,
    error: Option<&'a str>,
    success: Option<&'a str>,
    kind: InputKind,
    enabled: bool,
    readonly: bool,
    floating: bool,
    width: Option<f32>,
    height: f32,
    code: bool,
    visibility: Option<&'a mut bool>,
    indonesian: bool,
}

impl<'a> Input<'a> {
    pub fn new(value: &'a mut String) -> Self {
        Self {
            value,
            label: "",
            hint: "",
            help: "",
            error: None,
            success: None,
            kind: InputKind::Single,
            enabled: true,
            readonly: false,
            floating: false,
            width: None,
            height: 36.0,
            code: false,
            visibility: None,
            indonesian: false,
        }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    pub fn help(mut self, help: &'a str) -> Self {
        self.help = help;
        self
    }

    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    pub fn success(mut self, success: Option<&'a str>) -> Self {
        self.success = success;
        self
    }

    pub fn password(mut self) -> Self {
        self.kind = InputKind::Password;
        self
    }

    pub fn multiline(mut self, rows: usize) -> Self {
        self.kind = InputKind::Multiline(rows.max(1));
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn readonly(mut self) -> Self {
        self.readonly = true;
        self
    }

    pub fn floating(mut self) -> Self {
        self.floating = true;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn small(mut self) -> Self {
        self.height = 30.0;
        self
    }

    pub fn large(mut self) -> Self {
        self.height = 44.0;
        self
    }

    /// Control whether a password is visible using the caller's state.
    pub fn password_visible(mut self, visible: &'a mut bool) -> Self {
        self.kind = InputKind::Password;
        self.visibility = Some(visible);
        self
    }

    pub fn indonesian(mut self, indonesian: bool) -> Self {
        self.indonesian = indonesian;
        self
    }

    pub fn code(mut self) -> Self {
        self.code = true;
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            let c = colors(ui);
            let width = match self.width {
                Some(width) => width,
                None => ui.available_width(),
            };
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.y = 4.0;

            let floating = self.floating && self.kind == InputKind::Single;
            if !self.label.is_empty() && !floating {
                ui.label(RichText::new(self.label).size(14.0).color(c.text));
            }

            let id = ui.next_auto_id().with("bootstrap_input");
            let focus_id = id.with("focused");
            let visible_id = id.with("visible");
            let focused = state(ui.ctx(), focus_id, false);
            let mut visible = state(ui.ctx(), visible_id, false);
            if let Some(controlled) = self.visibility.as_ref() {
                visible = **controlled;
            }

            let mut border = stroke(c.border);
            if focused {
                border = Stroke::new(1.5_f32, Variant::Primary.color());
            }
            if self.error.is_some() {
                border = Stroke::new(1.5_f32, Variant::Danger.color());
            } else if self.success.is_some() {
                border = Stroke::new(1.5_f32, Variant::Success.color());
            }

            let mut background = c.background;
            if self.readonly || !self.enabled {
                background = c.subtle;
            }

            let response = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let mut input_width = width;
                    if self.kind == InputKind::Password {
                        input_width = (width - 46.0).max(60.0);
                    }

                    let mut edit = match self.kind {
                        InputKind::Multiline(rows) => {
                            egui::TextEdit::multiline(&mut *self.value).desired_rows(rows)
                        }
                        InputKind::Password => {
                            egui::TextEdit::singleline(&mut *self.value).password(!visible)
                        }
                        InputKind::Single => egui::TextEdit::singleline(&mut *self.value),
                    };

                    let mut height = self.height;
                    let margin;
                    if floating {
                        height = height.max(48.0);
                        margin = egui::Margin {
                            left: 10,
                            right: 10,
                            top: 20,
                            bottom: 4,
                        };
                        edit = edit.align(egui::Align2::LEFT_BOTTOM);
                    } else if matches!(self.kind, InputKind::Multiline(_)) {
                        margin = egui::Margin::symmetric(10, 8);
                        height = 0.0;
                    } else {
                        margin = egui::Margin::symmetric(10, 6);
                        edit = edit.align(egui::Align2::LEFT_CENTER);
                    }

                    if !floating {
                        edit = edit.hint_text(self.hint);
                    }
                    if self.code {
                        edit = edit.code_editor();
                    }
                    edit = edit
                        .id(id)
                        .desired_width(input_width)
                        .interactive(!self.readonly)
                        .text_color(c.text)
                        .frame(
                            egui::Frame::NONE
                                .fill(background)
                                .stroke(border)
                                .inner_margin(margin)
                                .corner_radius(6),
                        );

                    let response = if height > 0.0 {
                        ui.add_enabled_ui(self.enabled, |ui| {
                            ui.add_sized([input_width, height], edit)
                        })
                        .inner
                    } else {
                        ui.add_enabled(self.enabled, edit)
                    };

                    if floating {
                        let raised = response.has_focus() || !self.value.is_empty();
                        let (position, size) = if raised {
                            (response.rect.left_top() + egui::vec2(10.0, 11.0), 11.0)
                        } else {
                            (response.rect.left_center() + egui::vec2(10.0, 0.0), 14.0)
                        };
                        ui.painter().text(
                            position,
                            egui::Align2::LEFT_CENTER,
                            self.label,
                            egui::FontId::proportional(size),
                            c.muted,
                        );
                    }

                    if self.kind == InputKind::Password {
                        let (rect, toggle) = ui.allocate_exact_size(
                            egui::vec2(40.0, self.height),
                            egui::Sense::click(),
                        );
                        let mut fill = c.subtle;
                        if toggle.hovered() {
                            fill = c.border;
                        }
                        ui.painter().rect_filled(rect, 6, fill);
                        ui.painter().rect_stroke(
                            rect,
                            6,
                            stroke(c.border),
                            egui::StrokeKind::Inside,
                        );
                        paint_eye(ui, rect.center(), c.text, visible);
                        if toggle.clicked() {
                            visible = !visible;
                        }
                        let mut tooltip = "Show content";
                        if visible {
                            tooltip = "Hide content";
                        }
                        if self.indonesian {
                            tooltip = "Tampilkan konten";
                            if visible {
                                tooltip = "Sembunyikan konten";
                            }
                        }
                        toggle
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(tooltip);
                    }
                    response
                })
                .inner;

            set_state(ui.ctx(), focus_id, response.has_focus());
            set_state(ui.ctx(), visible_id, visible);
            if let Some(controlled) = self.visibility {
                *controlled = visible;
            }

            if let Some(error) = self.error {
                ui.label(
                    RichText::new(error)
                        .size(12.0)
                        .color(Variant::Danger.color()),
                );
            } else if let Some(success) = self.success {
                ui.label(
                    RichText::new(success)
                        .size(12.0)
                        .color(Variant::Success.color()),
                );
            } else if !self.help.is_empty() {
                ui.label(RichText::new(self.help).size(12.0).color(c.muted));
            }
            response
        })
        .inner
    }
}

fn paint_eye(ui: &egui::Ui, center: egui::Pos2, color: Color32, visible: bool) {
    let line = Stroke::new(1.5_f32, color);
    let mut upper = Vec::new();
    let mut lower = Vec::new();
    for i in 0..=16 {
        let t = i as f32 / 16.0;
        let x = center.x - 10.0 + 20.0 * t;
        let y = (t * std::f32::consts::PI).sin() * 6.5;
        upper.push(egui::pos2(x, center.y - y));
        lower.push(egui::pos2(x, center.y + y));
    }
    ui.painter().line(upper, line);
    ui.painter().line(lower, line);
    ui.painter().circle_filled(center, 2.8, color);
    if visible {
        ui.painter().line_segment(
            [
                center + egui::vec2(-9.0, 9.0),
                center + egui::vec2(9.0, -9.0),
            ],
            line,
        );
    }
}

pub fn search(ui: &mut egui::Ui, value: &mut String, hint: &str) -> egui::Response {
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 40.0).max(60.0);
        let mut response = Input::new(&mut *value).hint(hint).width(width).show(ui);
        if Button::new("×")
            .variant(Variant::Secondary)
            .outline()
            .size(ButtonSize::Small)
            .show(ui)
            .clicked()
        {
            value.clear();
            response.mark_changed();
        }
        response
    })
    .inner
}

/// An input with a text prefix and an action button attached on the right.
pub fn input_group(
    ui: &mut egui::Ui,
    value: &mut String,
    prefix: &str,
    action: &str,
    readonly: bool,
) -> (egui::Response, bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let c = colors(ui);
        if !prefix.is_empty() {
            egui::Frame::NONE
                .fill(c.subtle)
                .stroke(stroke(c.border))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(10, 9))
                .show(ui, |ui| {
                    ui.label(RichText::new(prefix).color(c.muted));
                });
        }

        let action_width = if action.is_empty() {
            0.0
        } else {
            ui.painter()
                .layout_no_wrap(action.to_string(), egui::FontId::proportional(14.0), c.text)
                .size()
                .x
                + 30.0
        };
        let width = (ui.available_width() - action_width).max(60.0);
        let mut input = Input::new(value).width(width);
        if readonly {
            input = input.readonly();
        }
        let response = input.show(ui);
        let mut clicked = false;
        if !action.is_empty() {
            clicked = Button::new(action)
                .variant(Variant::Secondary)
                .outline()
                .show(ui)
                .clicked();
        }
        (response, clicked)
    })
    .inner
}
