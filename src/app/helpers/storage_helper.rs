//! User JSON files in `%LOCALAPPDATA%\Segotep Be Aced`.
//!
//! Required on first run:
//! - `config.json` — device / sensor / theme settings
//!
//! Also migrates legacy `be-aced.toml` and `theme.json` when present
//! (from this folder, or from the folder beside the exe).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::config::app::AppConfig;
use crate::config::flash_profile::FlashProfile;
use crate::config::sensor_mapping::SensorMapping;
use crate::app::helpers::payload_helper;
use crate::app::utils::ui::theme::AppTheme;

pub const APP_DATA_FOLDER: &str = "Segotep Be Aced";
const OLD_APP_DATA_FOLDER: &str = "segotep-be-aced";

pub const CONFIG_FILE: &str = "config.json";
pub const LEGACY_THEME_FILE: &str = "theme.json";
pub const LEGACY_TOML: &str = "be-aced.toml";

pub fn config_path(dir: &Path) -> PathBuf {
    dir.join(CONFIG_FILE)
}

pub fn legacy_theme_path(dir: &Path) -> PathBuf {
    dir.join(LEGACY_THEME_FILE)
}

pub fn legacy_toml_path(dir: &Path) -> PathBuf {
    dir.join(LEGACY_TOML)
}

/// `%LOCALAPPDATA%\Segotep Be Aced` (same folder as the background daemon pid).
pub fn data_dir() -> PathBuf {
    let base = if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        PathBuf::from(local)
    } else {
        std::env::temp_dir()
    };
    base.join(APP_DATA_FOLDER)
}

/// Write missing `config.json` under LocalAppData and migrate legacy files once.
pub fn ensure_user_data() -> Result<(PathBuf, AppConfig)> {
    let dir = data_dir();
    fs::create_dir_all(&dir).with_context(|| format!("create data dir {}", dir.display()))?;

    copy_legacy_from_old_data_dir(&dir)?;
    copy_legacy_from_install_dir(&dir)?;
    migrate_legacy_toml(&dir)?;

    let config_file = config_path(&dir);
    let mut config = if config_file.is_file() {
        AppConfig::load(&config_file)?
    } else {
        let config = AppConfig::default();
        config.save(&config_file)?;
        tracing::info!(path = %config_file.display(), "created default config.json");
        config
    };

    if migrate_legacy_theme_json(&dir, &mut config)? {
        config.save(&config_file)?;
    }

    Ok((dir, config))
}

/// Copy JSON / legacy config from the previous `%LOCALAPPDATA%\segotep-be-aced` folder.
fn copy_legacy_from_old_data_dir(dir: &Path) -> Result<()> {
    let base = if let Some(parent) = dir.parent() {
        parent
    } else {
        return Ok(());
    };
    let old = base.join(OLD_APP_DATA_FOLDER);
    if old == dir {
        return Ok(());
    }
    copy_missing_user_files(&old, dir)
}

/// Copy JSON / legacy config that older builds stored beside the exe.
fn copy_legacy_from_install_dir(dir: &Path) -> Result<()> {
    let install = if let Ok(path) = payload_helper::install_dir() {
        path
    } else {
        return Ok(());
    };
    if install == dir {
        return Ok(());
    }

    copy_missing_user_files(&install, dir)
}

fn copy_missing_user_files(from: &Path, to: &Path) -> Result<()> {
    for name in [CONFIG_FILE, LEGACY_THEME_FILE, LEGACY_TOML] {
        let src = from.join(name);
        let dst = to.join(name);
        if src.is_file() && !dst.is_file() {
            fs::copy(&src, &dst).with_context(|| {
                format!("copy {} -> {}", src.display(), dst.display())
            })?;
            tracing::info!(from = %src.display(), to = %dst.display(), "copied user file to LocalAppData");
        }
    }
    Ok(())
}

fn migrate_legacy_toml(dir: &Path) -> Result<()> {
    let toml_path = legacy_toml_path(dir);
    if !toml_path.is_file() {
        return Ok(());
    }

    let config_file = config_path(dir);
    if config_file.is_file() {
        return Ok(());
    }

    let text = fs::read_to_string(&toml_path)
        .with_context(|| format!("read legacy {}", toml_path.display()))?;
    let legacy: LegacyToml = toml::from_str(&text)
        .with_context(|| format!("parse legacy {}", toml_path.display()))?;

    let config = AppConfig {
        interval_ms: legacy.interval_ms.unwrap_or(1000),
        theme: legacy.theme.unwrap_or_default(),
        language: crate::app::utils::locale::i18n::Language::English,
        flash: legacy.flash.unwrap_or_default(),
        sensors: legacy.sensors.unwrap_or_default(),
        vendor_id: legacy.vendor_id,
        product_id: legacy.product_id,
    };
    config.save(&config_file)?;
    tracing::info!(path = %config_file.display(), "migrated config from be-aced.toml");

    Ok(())
}

/// Fold legacy `theme.json` into `config.json`, then remove `theme.json`.
fn migrate_legacy_theme_json(dir: &Path, config: &mut AppConfig) -> Result<bool> {
    let theme_file = legacy_theme_path(dir);
    if !theme_file.is_file() {
        return Ok(false);
    }

    #[derive(Deserialize)]
    struct LegacyTheme {
        theme: AppTheme,
    }

    let legacy: LegacyTheme = read_json(&theme_file)?;
    config.theme = legacy.theme;
    let _ = fs::remove_file(&theme_file);
    tracing::info!(
        path = %theme_file.display(),
        theme = %config.theme.label(config.language),
        "migrated theme.json into config.json"
    );
    Ok(true)
}

/// Pretty-print JSON with trailing newline.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(value)?;
    fs::write(path, format!("{text}\n")).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))
}

#[derive(Debug, Deserialize)]
struct LegacyToml {
    interval_ms: Option<u64>,
    theme: Option<AppTheme>,
    flash: Option<FlashProfile>,
    sensors: Option<SensorMapping>,
    vendor_id: Option<u16>,
    product_id: Option<u16>,
}
