/// Screen-mode device used when a `screen` marker file exists (BeAced path).
pub const SCREEN_VID: u16 = 1046; // 0x0416 Nuvoton
pub const SCREEN_PID: u16 = 24577; // 0x6001

/// Non-screen Segotep Digital HID product.
pub const LEGACY_VID: u16 = 6790; // 0x1A86
pub const LEGACY_PID: u16 = 40961; // 0xA001

pub const WINDOW_TITLE: &str = "Segotep BeAced";

pub const WIN_W: f32 = 760.0;
pub const WIN_H: f32 = 500.0;
pub const WIN_MIN_W: f32 = 680.0;
pub const WIN_MIN_H: f32 = 420.0;
