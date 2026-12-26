use crate::views::components::button::{Button, ButtonSize};
use crate::views::components::common::Variant;
use eframe::egui::{self, RichText};

/// Sections with navigation that follows the current scroll position.
pub fn scrollspy(
    ui: &mut egui::Ui,
    id: &str,
    titles: &[&str],
    active: &mut usize,
    height: f32,
    mut contents: impl FnMut(&mut egui::Ui, usize),
) {
    ui.push_id(id, |ui| {
        let mut requested = None;
        ui.horizontal_wrapped(|ui| {
            for (index, title) in titles.iter().enumerate() {
                let mut button = Button::new(title).size(ButtonSize::Small);
                if *active != index {
                    button = button.variant(Variant::Secondary).link();
                }
                if button.show(ui).clicked() {
                    requested = Some(index);
                }
            }
        });
        ui.add_space(8.0);

        egui::ScrollArea::vertical()
            .id_salt(id)
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let top = ui.clip_rect().top();
                let mut visible = 0;
                for (index, title) in titles.iter().enumerate() {
                    let header = ui.label(RichText::new(*title).size(18.0).strong());
                    if header.rect.top() <= top + 24.0 {
                        visible = index;
                    }
                    if requested == Some(index) {
                        header.scroll_to_me(Some(egui::Align::Min));
                    }
                    ui.add_space(8.0);
                    contents(ui, index);
                    ui.add_space(16.0);
                }
                match requested {
                    Some(index) => *active = index,
                    None => *active = visible,
                }
            });
    });
}
