use crate::views::components::button::Button;
use crate::views::components::common::{accent_text, colors, mix, popup, Variant};
use eframe::egui::{self, RichText};

pub struct DropdownItem<'a> {
    pub label: &'a str,
    pub enabled: bool,
    pub danger: bool,
}

impl<'a> DropdownItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            enabled: true,
            danger: false,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

/// An item with an empty label is displayed as a divider.
pub fn dropdown(
    ui: &mut egui::Ui,
    label: &str,
    variant: Variant,
    items: &[DropdownItem<'_>],
) -> Option<usize> {
    let response = Button::new(label).variant(variant).dropdown().show(ui);
    let mut selected = None;
    let frame = popup(ui);

    egui::Popup::menu(&response)
        .frame(frame)
        .gap(4.0)
        .width(200.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.set_min_width(180.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            for (index, item) in items.iter().enumerate() {
                if item.label.is_empty() {
                    ui.separator();
                    continue;
                }
                let clicked = dropdown_item(ui, item);
                if clicked {
                    selected = Some(index);
                    ui.close();
                }
            }
        });
    selected
}

/// A single dropdown or context-menu item.
pub fn dropdown_item(ui: &mut egui::Ui, item: &DropdownItem<'_>) -> bool {
    let c = colors(ui);
    let mut color = c.text;
    if item.danger {
        color = accent_text(ui, Variant::Danger);
    }
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(10.0, 8.0);
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.hovered.weak_bg_fill = mix(c.surface, Variant::Primary.color(), 0.1);
        widgets.hovered.bg_stroke = egui::Stroke::NONE;
        widgets.hovered.corner_radius = egui::CornerRadius::same(4);
        widgets.active.weak_bg_fill = mix(c.surface, Variant::Primary.color(), 0.18);
        widgets.active.corner_radius = egui::CornerRadius::same(4);
        ui.add_enabled(
            item.enabled,
            egui::Button::new(RichText::new(item.label).color(color))
                .frame_when_inactive(false)
                .min_size(egui::vec2(180.0, 32.0)),
        )
        .clicked()
    })
    .inner
}

/// Shared styling for nested menus in the navigation bar.
pub fn dropdown_style(style: &mut egui::Style) {
    let dark = style.visuals.dark_mode;
    let mut surface = egui::Color32::WHITE;
    let mut border = egui::Color32::from_rgb(222, 226, 230);
    if dark {
        surface = egui::Color32::from_rgb(33, 37, 41);
        border = egui::Color32::from_rgb(73, 80, 87);
    }
    style.visuals.window_fill = surface;
    style.visuals.window_stroke = crate::views::components::common::stroke(border);
    style.visuals.menu_corner_radius = egui::CornerRadius::same(8);
    style.visuals.widgets.hovered.weak_bg_fill = mix(surface, Variant::Primary.color(), 0.1);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(4);
    style.visuals.widgets.active.weak_bg_fill = mix(surface, Variant::Primary.color(), 0.18);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(4);
}
