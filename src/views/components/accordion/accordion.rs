use crate::views::components::collapse::collapse;
use eframe::egui;

/// Only one section can be open at a time.
pub fn accordion(
    ui: &mut egui::Ui,
    id: &str,
    titles: &[&str],
    active: &mut Option<usize>,
    mut contents: impl FnMut(&mut egui::Ui, usize),
) {
    ui.push_id(id, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (index, title) in titles.iter().enumerate() {
            let mut open = *active == Some(index);
            collapse(ui, &format!("{id}_{index}"), title, &mut open, |ui| {
                contents(ui, index);
            });
            if open {
                *active = Some(index);
            } else if *active == Some(index) {
                *active = None;
            }
        }
    });
}
