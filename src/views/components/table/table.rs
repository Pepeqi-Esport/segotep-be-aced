use crate::views::components::common::{colors, mix, stroke, Variant};
use eframe::egui::{self, RichText};

/// Simple table with equal-width columns. Returns the clicked row.
pub fn table(
    ui: &mut egui::Ui,
    headers: &[&str],
    rows: &[Vec<String>],
    selected: &mut Option<usize>,
    striped: bool,
) -> Option<usize> {
    if headers.is_empty() {
        return None;
    }
    let c = colors(ui);
    let width = ui.available_width();
    let column_width = width / headers.len() as f32;
    let mut clicked = None;

    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let (header_rect, _) =
            ui.allocate_exact_size(egui::vec2(width, 38.0), egui::Sense::hover());
        ui.painter().rect_filled(header_rect, 0, c.subtle);
        for (column, header) in headers.iter().enumerate() {
            paint_cell(ui, header_rect, column, column_width, header, c.text);
        }
        ui.painter().hline(
            header_rect.x_range(),
            header_rect.bottom(),
            stroke(c.border),
        );

        for (index, row) in rows.iter().enumerate() {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::click());
            let mut fill = c.surface;
            if striped && index % 2 == 1 {
                fill = c.subtle;
            }
            if response.hovered() {
                fill = mix(c.surface, Variant::Primary.color(), 0.06);
            }
            if *selected == Some(index) {
                fill = mix(c.surface, Variant::Primary.color(), 0.18);
            }
            ui.painter().rect_filled(rect, 0, fill);
            for (column, cell) in row.iter().take(headers.len()).enumerate() {
                paint_cell(ui, rect, column, column_width, cell, c.text);
            }
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), stroke(c.border));
            if response.clicked() {
                *selected = Some(index);
                clicked = Some(index);
            }
        }
        if rows.is_empty() {
            ui.add_space(12.0);
            ui.label(RichText::new("No data").color(c.muted));
            ui.add_space(12.0);
        }
    });
    clicked
}

fn paint_cell(
    ui: &egui::Ui,
    row: egui::Rect,
    column: usize,
    width: f32,
    text: &str,
    color: egui::Color32,
) {
    let left = row.left() + column as f32 * width;
    let cell = egui::Rect::from_min_max(
        egui::pos2(left + 10.0, row.top()),
        egui::pos2((left + width - 10.0).max(left + 10.0), row.bottom()),
    );
    ui.painter()
        .with_clip_rect(cell.intersect(ui.clip_rect()))
        .text(
            cell.left_center(),
            egui::Align2::LEFT_CENTER,
            text,
            egui::FontId::proportional(14.0),
            color,
        );
}

/// Apply Bootstrap colors to an existing interactive table.
/// This keeps sorting, multiple selection, resizing, and context menus working.
pub fn table_style(ui: &mut egui::Ui) {
    let c = colors(ui);
    let visuals = ui.visuals_mut();
    visuals.faint_bg_color = c.subtle;
    visuals.selection.bg_fill = mix(c.surface, Variant::Primary.color(), 0.2);
    visuals.selection.stroke = stroke(c.text);
    visuals.widgets.noninteractive.fg_stroke = stroke(c.text);
    visuals.widgets.hovered.bg_fill = mix(c.surface, Variant::Primary.color(), 0.08);
}

pub fn table_frame(ui: &egui::Ui) -> egui::Frame {
    let c = colors(ui);
    egui::Frame::NONE
        .fill(c.surface)
        .stroke(stroke(c.border))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(6, 4))
}

pub fn table_header(ui: &mut egui::Ui) {
    let c = colors(ui);
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0, c.subtle);
    ui.painter()
        .hline(rect.x_range(), rect.bottom(), stroke(c.border));
}

/// File or folder name with an icon, used inside an interactive table.
pub fn table_icon_cell(
    ui: &mut egui::Ui,
    icon: &egui::TextureHandle,
    label: &str,
    selected: bool,
) -> egui::Response {
    let c = colors(ui);
    let height = ui.available_height().max(20.0);
    let width = ui.available_width().max(40.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if response.hovered() && !selected {
            ui.painter()
                .rect_filled(rect, 4, mix(c.surface, Variant::Primary.color(), 0.08));
        }
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.image(
            icon.id(),
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 6.0, rect.center().y - 8.0),
                egui::vec2(16.0, 16.0),
            ),
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        painter.text(
            egui::pos2(rect.left() + 30.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.5),
            c.text,
        );
    }
    response
}

/// Paint the background and border behind a table that fills a given area.
pub fn table_background(ui: &egui::Ui, rect: egui::Rect) {
    let c = colors(ui);
    ui.painter().rect(
        rect,
        6,
        c.surface,
        stroke(c.border),
        egui::StrokeKind::Inside,
    );
}
