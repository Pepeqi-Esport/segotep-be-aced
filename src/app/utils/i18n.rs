//! English / Indonesia UI strings (same pattern as redis-manager).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "en", alias = "english")]
    English,
    #[serde(
        rename = "id",
        alias = "in",
        alias = "indonesia",
        alias = "indonesian",
        alias = "bahasa"
    )]
    Indonesian,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Indonesian];

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Indonesian => "Indonesia",
        }
    }

    pub fn t(self) -> Texts {
        match self {
            Self::English => Texts::english(),
            Self::Indonesian => Texts::indonesian(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Texts {
    pub app_subtitle: &'static str,
    pub connected: &'static str,
    pub device_offline: &'static str,

    pub metrics: &'static str,
    pub live_reading: &'static str,
    pub overview: &'static str,
    pub settings: &'static str,
    pub device: &'static str,

    pub display_on: &'static str,
    pub launch_on_startup: &'static str,
    pub tray_hint: &'static str,
    pub quit_completely: &'static str,
    pub shutting_down: &'static str,
    pub stopping_sensors: &'static str,

    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,

    pub check_for_updates: &'static str,
    pub checking_for_updates: &'static str,
    pub update_available: &'static str,
    pub update_ready_body: &'static str,
    pub update: &'static str,
    pub updating: &'static str,
    pub checking_updates: &'static str,
    pub downloading_update: &'static str,
    pub up_to_date: &'static str,
    pub update_is_available: &'static str,
    pub updating_will_restart: &'static str,
    pub updating_via_installer: &'static str,

    pub autostart_enabled: &'static str,
    pub autostart_disabled: &'static str,
    pub autostart_failed: &'static str,
    pub theme_saved: &'static str,
    pub theme_save_failed: &'static str,
    pub language_save_failed: &'static str,
    pub error_prefix: &'static str,

    pub cpu_temp: &'static str,
    pub cpu_load: &'static str,
    pub cpu_clock: &'static str,
    pub cpu_power: &'static str,
    pub gpu_temp: &'static str,
    pub gpu_load: &'static str,
    pub gpu_clock: &'static str,
    pub gpu_power: &'static str,
    pub short_temp: &'static str,
    pub short_load: &'static str,
    pub short_clock: &'static str,
    pub short_power: &'static str,
}

impl Texts {
    fn english() -> Self {
        Self {
            app_subtitle: "Digital display companion",
            connected: "Connected",
            device_offline: "Device offline",

            metrics: "Metrics",
            live_reading: "Live reading",
            overview: "Overview",
            settings: "Settings",
            device: "Device",

            display_on: "Display on",
            launch_on_startup: "Launch on startup",
            tray_hint: "Close keeps the display updating in the tray. Click the tray icon to open again.",
            quit_completely: "Quit completely",
            shutting_down: "Shutting down…",
            stopping_sensors: "Stopping sensors and releasing drivers",

            theme_system: "System",
            theme_light: "Light",
            theme_dark: "Dark",

            check_for_updates: "Check for updates",
            checking_for_updates: "Checking for updates…",
            update_available: "Update {version} available",
            update_ready_body: "A newer Segotep BeAced build is ready to install.",
            update: "Update",
            updating: "Updating…",
            checking_updates: "Checking for updates…",
            downloading_update: "Downloading update…",
            up_to_date: "You're up to date ({version}).",
            update_is_available: "Update {version} is available.",
            updating_will_restart: "Updating to {version}… Segotep BeAced will restart.",
            updating_via_installer: "Opening setup {version}… Approve UAC if prompted, then finish the installer.",

            autostart_enabled: "Autostart enabled",
            autostart_disabled: "Autostart disabled",
            autostart_failed: "Autostart failed: {error}",
            theme_saved: "Theme: {theme}",
            theme_save_failed: "Theme save failed: {error}",
            language_save_failed: "Language save failed: {error}",
            error_prefix: "Error",

            cpu_temp: "CPU Temperature",
            cpu_load: "CPU Load",
            cpu_clock: "CPU Clock",
            cpu_power: "CPU Power",
            gpu_temp: "GPU Temperature",
            gpu_load: "GPU Load",
            gpu_clock: "GPU Clock",
            gpu_power: "GPU Power",
            short_temp: "Temp",
            short_load: "Load",
            short_clock: "Clock",
            short_power: "Power",
        }
    }

    fn indonesian() -> Self {
        Self {
            app_subtitle: "Pendamping layar digital",
            connected: "Terhubung",
            device_offline: "Perangkat offline",

            metrics: "Metrik",
            live_reading: "Pembacaan langsung",
            overview: "Ringkasan",
            settings: "Pengaturan",
            device: "Perangkat",

            display_on: "Layar menyala",
            launch_on_startup: "Jalankan saat startup",
            tray_hint: "Menutup jendela tetap memperbarui layar di tray. Klik ikon tray untuk membuka lagi.",
            quit_completely: "Keluar sepenuhnya",
            shutting_down: "Mematikan…",
            stopping_sensors: "Menghentikan sensor dan melepaskan driver",

            theme_system: "Sistem",
            theme_light: "Terang",
            theme_dark: "Gelap",

            check_for_updates: "Periksa pembaruan",
            checking_for_updates: "Memeriksa pembaruan…",
            update_available: "Pembaruan {version} tersedia",
            update_ready_body: "Versi Segotep BeAced yang lebih baru siap dipasang.",
            update: "Perbarui",
            updating: "Memperbarui…",
            checking_updates: "Memeriksa pembaruan…",
            downloading_update: "Mengunduh pembaruan…",
            up_to_date: "Anda sudah memakai versi terbaru ({version}).",
            update_is_available: "Pembaruan {version} tersedia.",
            updating_will_restart: "Memperbarui ke {version}… Segotep BeAced akan dimulai ulang.",
            updating_via_installer: "Membuka setup {version}… Setujui UAC jika diminta, lalu selesaikan installer.",

            autostart_enabled: "Autostart diaktifkan",
            autostart_disabled: "Autostart dinonaktifkan",
            autostart_failed: "Autostart gagal: {error}",
            theme_saved: "Tema: {theme}",
            theme_save_failed: "Gagal menyimpan tema: {error}",
            language_save_failed: "Gagal menyimpan bahasa: {error}",
            error_prefix: "Kesalahan",

            cpu_temp: "Suhu CPU",
            cpu_load: "Beban CPU",
            cpu_clock: "Clock CPU",
            cpu_power: "Daya CPU",
            gpu_temp: "Suhu GPU",
            gpu_load: "Beban GPU",
            gpu_clock: "Clock GPU",
            gpu_power: "Daya GPU",
            short_temp: "Suhu",
            short_load: "Beban",
            short_clock: "Clock",
            short_power: "Daya",
        }
    }

    pub fn with_version(template: &str, version: &str) -> String {
        template.replace("{version}", version)
    }

    pub fn with_error(template: &str, error: &str) -> String {
        template.replace("{error}", error)
    }

    pub fn with_theme(template: &str, theme: &str) -> String {
        template.replace("{theme}", theme)
    }

    pub fn error(&self, detail: &str) -> String {
        format!("{}: {detail}", self.error_prefix)
    }
}
