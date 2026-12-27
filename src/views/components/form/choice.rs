use crate::views::components::common::{colors, mix, stroke, Variant};
use eframe::egui::{self, Color32, Sense, Stroke};

pub fn checkbox(ui: &mut egui::Ui, checked: &mut bool, label: &str) -> egui::Response {
    choice(ui, checked, label, false)
}

pub fn radio(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
    let mut checked = selected;
    choice(ui, &mut checked, label, true)
}

pub fn radio_value<T: PartialEq + Clone>(
    ui: &mut egui::Ui,
    current: &mut T,
    value: T,
    label: &str,
) -> egui::Response {
    let mut response = radio(ui, *current == value, label);
    if response.clicked() && *current != value {
        *current = value;
        response.mark_changed();
    }
    response
}

fn choice(ui: &mut egui::Ui, checked: &mut bool, label: &str, is_radio: bool) -> egui::Response {
    let c = colors(ui);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), egui::FontId::proportional(14.0), c.text);
    let mut width = 20.0;
    if !label.is_empty() {
        width += 8.0 + galley.size().x;
    }
    let (rect, mut response) = ui.allocate_exact_size(egui::vec2(width, 24.0), Sense::click());
    if response.clicked() {
        if is_radio {
            if !*checked {
                *checked = true;
                response.mark_changed();
            }
        } else {
            *checked = !*checked;
            response.mark_changed();
        }
    }

    let box_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 9.0, rect.center().y),
        egui::vec2(18.0, 18.0),
    );
    let primary = Variant::Primary.color();
    let mut fill = c.background;
    let mut border = c.border;
    if *checked {
        fill = primary;
        border = primary;
    } else if response.hovered() || response.has_focus() {
        border = primary;
    }

    if is_radio {
        ui.painter().circle_filled(box_rect.center(), 9.0, fill);
        ui.painter()
            .circle_stroke(box_rect.center(), 9.0, stroke(border));
        if *checked {
            ui.painter()
                .circle_filled(box_rect.center(), 3.5, Color32::WHITE);
        }
    } else {
        ui.painter().rect_filled(box_rect, 4, fill);
        ui.painter()
            .rect_stroke(box_rect, 4, stroke(border), egui::StrokeKind::Inside);
        if *checked {
            let center = box_rect.center();
            let line = Stroke::new(2.0_f32, Color32::WHITE);
            ui.painter().line_segment(
                [
                    center + egui::vec2(-5.0, 0.0),
                    center + egui::vec2(-1.5, 3.5),
                ],
                line,
            );
            ui.painter().line_segment(
                [
                    center + egui::vec2(-1.5, 3.5),
                    center + egui::vec2(5.0, -4.0),
                ],
                line,
            );
        }
    }

    ui.painter().galley(
        egui::pos2(rect.left() + 28.0, rect.center().y - galley.size().y / 2.0),
        galley,
        c.text,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn switch(ui: &mut egui::Ui, on: &mut bool, label: &str) -> egui::Response {
    let c = colors(ui);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), egui::FontId::proportional(14.0), c.text);
    let (rect, mut response) =
        ui.allocate_exact_size(egui::vec2(48.0 + galley.size().x, 26.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let amount = ui.ctx().animate_bool_with_time(response.id, *on, 0.15);
    let track = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - 10.0),
        egui::vec2(40.0, 20.0),
    );
    let fill = mix(c.border, Variant::Primary.color(), amount);
    ui.painter().rect_filled(track, 10, fill);
    if response.has_focus() {
        ui.painter().rect_stroke(
            track.expand(2.0),
            12,
            stroke(Variant::Primary.color()),
            egui::StrokeKind::Outside,
        );
    }
    let knob = egui::pos2(track.left() + 10.0 + 20.0 * amount, track.center().y);
    ui.painter().circle_filled(knob, 7.0, Color32::WHITE);
    ui.painter().galley(
        egui::pos2(rect.left() + 48.0, rect.center().y - galley.size().y / 2.0),
        galley,
        c.text,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
