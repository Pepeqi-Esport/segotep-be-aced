use eframe::egui::{self, Color32, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Primary,
    Secondary,
    Success,
    Danger,
    Warning,
    Info,
    Light,
    Dark,
}

impl Variant {
    pub fn color(self) -> Color32 {
        match self {
            Variant::Primary => Color32::from_rgb(13, 110, 253),
            Variant::Secondary => Color32::from_rgb(108, 117, 125),
            Variant::Success => Color32::from_rgb(25, 135, 84),
            Variant::Danger => Color32::from_rgb(220, 53, 69),
            Variant::Warning => Color32::from_rgb(255, 193, 7),
            Variant::Info => Color32::from_rgb(13, 202, 240),
            Variant::Light => Color32::from_rgb(248, 249, 250),
            Variant::Dark => Color32::from_rgb(33, 37, 41),
        }
    }

    pub fn text_color(self) -> Color32 {
        match self {
            Variant::Warning | Variant::Info | Variant::Light => Color32::from_rgb(33, 37, 41),
            _ => Color32::WHITE,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub background: Color32,
    pub surface: Color32,
    pub subtle: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
}

pub fn colors(ui: &egui::Ui) -> Colors {
    if ui.visuals().dark_mode {
        Colors {
            background: Color32::from_rgb(33, 37, 41),
            surface: Color32::from_rgb(33, 37, 41),
            subtle: Color32::from_rgb(44, 48, 52),
            border: Color32::from_rgb(73, 80, 87),
            text: Color32::from_rgb(222, 226, 230),
            muted: Color32::from_rgb(173, 181, 189),
        }
    } else {
        Colors {
            background: Color32::WHITE,
            surface: Color32::WHITE,
            subtle: Color32::from_rgb(248, 249, 250),
            border: Color32::from_rgb(222, 226, 230),
            text: Color32::from_rgb(33, 37, 41),
            muted: Color32::from_rgb(108, 117, 125),
        }
    }
}

pub fn mix(base: Color32, other: Color32, amount: f32) -> Color32 {
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount).round() as u8;
    Color32::from_rgb(
        channel(base.r(), other.r()),
        channel(base.g(), other.g()),
        channel(base.b(), other.b()),
    )
}

pub fn stroke(color: Color32) -> Stroke {
    Stroke::new(1.0_f32, color)
}

pub fn panel(ui: &egui::Ui) -> egui::Frame {
    let c = colors(ui);
    egui::Frame::NONE
        .fill(c.surface)
        .stroke(stroke(c.border))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(16))
}

pub fn popup(ui: &egui::Ui) -> egui::Frame {
    let c = colors(ui);
    egui::Frame::NONE
        .fill(c.surface)
        .stroke(stroke(c.border))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(8))
        .shadow(egui::Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(40),
        })
}

pub fn accent_text(ui: &egui::Ui, variant: Variant) -> Color32 {
    if ui.visuals().dark_mode {
        if variant == Variant::Dark {
            return Color32::from_rgb(222, 226, 230);
        }
        mix(variant.color(), Color32::WHITE, 0.35)
    } else {
        if variant == Variant::Light {
            return Color32::from_rgb(33, 37, 41);
        }
        if variant == Variant::Warning || variant == Variant::Info {
            return mix(variant.color(), Color32::BLACK, 0.55);
        }
        variant.color()
    }
}

pub fn state<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, id: egui::Id, default: T) -> T {
    match ctx.data(|data| data.get_temp::<T>(id)) {
        Some(value) => value,
        None => default,
    }
}

pub fn set_state<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, id: egui::Id, value: T) {
    ctx.data_mut(|data| data.insert_temp(id, value));
}
