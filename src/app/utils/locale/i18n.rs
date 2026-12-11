//! English / Indonesia UI strings loaded from `src/locale/*.json`.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

const EN_JSON: &str = include_str!("../../../locale/en.json");
const ID_JSON: &str = include_str!("../../../locale/id.json");

static EN_TEXTS: OnceLock<Texts> = OnceLock::new();
static ID_TEXTS: OnceLock<Texts> = OnceLock::new();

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

    pub fn t(self) -> &'static Texts {
        match self {
            Self::English => EN_TEXTS.get_or_init(|| {
                serde_json::from_str(EN_JSON).expect("invalid src/locale/en.json")
            }),
            Self::Indonesian => ID_TEXTS.get_or_init(|| {
                serde_json::from_str(ID_JSON).expect("invalid src/locale/id.json")
            }),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Texts {
    pub app_subtitle: String,
    pub connected: String,
    pub device_offline: String,

    pub metrics: String,
    pub settings: String,

    pub display_on: String,
    pub launch_on_startup: String,
    pub tray_hint: String,
    pub quit_completely: String,
    pub shutting_down: String,
    pub stopping_sensors: String,

    pub theme_system: String,
    pub theme_light: String,
    pub theme_dark: String,

    pub check_for_updates: String,
    pub checking_for_updates: String,
    pub update_available: String,
    pub update_ready_body: String,
    pub update: String,
    pub updating: String,
    pub checking_updates: String,
    pub downloading_update: String,
    pub up_to_date: String,
    pub update_is_available: String,
    pub updating_will_restart: String,
    pub updating_via_installer: String,

    pub autostart_enabled: String,
    pub autostart_disabled: String,
    pub autostart_failed: String,
    pub theme_saved: String,
    pub theme_save_failed: String,
    pub language_save_failed: String,
    pub error_prefix: String,

    pub cpu_temp: String,
    pub cpu_load: String,
    pub cpu_clock: String,
    pub cpu_power: String,
    pub gpu_temp: String,
    pub gpu_load: String,
    pub gpu_clock: String,
    pub gpu_power: String,
}

impl Texts {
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
