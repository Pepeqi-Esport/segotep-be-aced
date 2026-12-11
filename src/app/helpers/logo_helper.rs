//! Shared BeAced brand logo & icon (in-app header logo from `logo.png`,
//! window & tray icons from `logo.ico`).

use std::io::Cursor;

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::imageops::FilterType;

const LOGO_PNG: &[u8] = include_bytes!("../../../assets/images/logo.png");
const LOGO_ICO: &[u8] = include_bytes!("../../../assets/images/logo.ico");

fn decode_png_rgba(size: u32) -> (Vec<u8>, u32, u32) {
    let img = image::load_from_memory(LOGO_PNG)
        .expect("assets/images/logo.png")
        .into_rgba8();
    let resized = if img.width() == size && img.height() == size {
        img
    } else {
        image::imageops::resize(&img, size, size, FilterType::Lanczos3)
    };
    let (w, h) = resized.dimensions();
    (resized.into_raw(), w, h)
}

fn decode_ico_rgba(target_size: u32) -> (Vec<u8>, u32, u32) {
    let icon_dir = ico::IconDir::read(Cursor::new(LOGO_ICO)).expect("assets/images/logo.ico");

    // Pick exact target size if present; otherwise pick the largest frame for crisp downscaling.
    let chosen = icon_dir
        .entries()
        .iter()
        .find(|entry| entry.width() == target_size && entry.height() == target_size)
        .or_else(|| {
            icon_dir
                .entries()
                .iter()
                .max_by_key(|entry| entry.width().max(entry.height()))
        })
        .expect("logo.ico must contain at least one icon entry");

    let decoded = chosen.decode().expect("decode logo.ico entry");
    let width = decoded.width();
    let height = decoded.height();
    let rgba = decoded.rgba_data().to_vec();

    if width == target_size && height == target_size {
        return (rgba, width, height);
    }

    let img = image::RgbaImage::from_raw(width, height, rgba).expect("valid ico rgba buffer");
    let resized = image::imageops::resize(&img, target_size, target_size, FilterType::Lanczos3);
    let (w, h) = resized.dimensions();
    (resized.into_raw(), w, h)
}

pub fn window_icon() -> egui::IconData {
    let (rgba, width, height) = decode_ico_rgba(256);
    egui::IconData {
        rgba,
        width,
        height,
    }
}

pub fn tray_icon() -> tray_icon::Icon {
    let (rgba, width, height) = decode_ico_rgba(32);
    tray_icon::Icon::from_rgba(rgba, width, height).expect("tray logo icon")
}

/// GPU texture for the in-app header (loaded from `assets/images/logo.png`).
pub fn load_texture(ctx: &egui::Context) -> TextureHandle {
    let (rgba, w, h) = decode_png_rgba(256);
    let color = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    ctx.load_texture("beaced_logo", color, TextureOptions::LINEAR)
}
