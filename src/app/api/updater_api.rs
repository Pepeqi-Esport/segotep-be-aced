//! External updater HTTP API client (see `.env` for `API_UPDATE_URL` & `API_UPDATE_CODE`).

use std::fs::File;
use std::io::{copy, Write};
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

const DEFAULT_API_UPDATE_URL: &str = "https://app-updater.fikrisabriansyah.my.id";
const DEFAULT_API_UPDATE_CODE: &str = "segote_be_aced";

#[derive(Deserialize)]
struct ApiResponse {
    status: bool,
    #[serde(default)]
    message: String,
    data: Option<AppReleaseData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppReleaseData {
    pub version: String,
    pub windows_x64_installer_file_url: Option<String>,
    pub windows_x64_portable_file_url: Option<String>,
    pub windows_arm64_installer_file_url: Option<String>,
    pub windows_arm64_portable_file_url: Option<String>,
}

fn env_or_embedded(runtime_key: &str, embedded: Option<&str>, fallback: &str) -> String {
    if let Ok(value) = std::env::var(runtime_key) {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Some(value) = embedded {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    fallback.to_string()
}

pub fn api_update_url() -> String {
    let base = env_or_embedded(
        "API_UPDATE_URL",
        option_env!("API_UPDATE_URL"),
        DEFAULT_API_UPDATE_URL,
    );
    let code = env_or_embedded(
        "API_UPDATE_CODE",
        option_env!("API_UPDATE_CODE"),
        DEFAULT_API_UPDATE_CODE,
    );
    format!(
        "{}/api/application/detail?code={}",
        base.trim_end_matches('/'),
        code
    )
}

pub fn fetch_release_detail() -> Result<AppReleaseData, String> {
    let url = api_update_url();
    let body = ureq::get(&url)
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| format!("update check failed: {e}"))?
        .into_string()
        .map_err(|e| format!("update check failed: {e}"))?;

    let parsed: ApiResponse =
        serde_json::from_str(&body).map_err(|e| format!("invalid update response: {e}"))?;

    if !parsed.status {
        let msg = if parsed.message.trim().is_empty() {
            "update API returned an error".to_string()
        } else {
            parsed.message
        };
        return Err(msg);
    }

    match parsed.data {
        Some(data) => Ok(data),
        None => Err("update API returned no application data".to_string()),
    }
}

pub fn remote_file_available(url: &str) -> bool {
    let head = ureq::head(url).timeout(Duration::from_secs(10)).call();
    match head {
        Ok(resp) => (200..400).contains(&resp.status()),
        Err(ureq::Error::Status(code, _)) => (200..400).contains(&code),
        Err(_) => {
            let ranged = ureq::get(url)
                .set("Range", "bytes=0-0")
                .timeout(Duration::from_secs(10))
                .call();
            match ranged {
                Ok(resp) => {
                    matches!(resp.status(), 200 | 206) || (200..400).contains(&resp.status())
                }
                Err(ureq::Error::Status(code, _)) => {
                    matches!(code, 200 | 206) || (200..400).contains(&code)
                }
                Err(_) => false,
            }
        }
    }
}

pub fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let response = ureq::get(url)
        .timeout(Duration::from_secs(120))
        .call()
        .map_err(|e| format!("download failed: {e}"))?;

    let mut reader = response.into_reader();
    let mut file =
        File::create(dest).map_err(|e| format!("failed to create {}: {e}", dest.display()))?;
    copy(&mut reader, &mut file).map_err(|e| format!("failed to write download: {e}"))?;
    file.flush()
        .map_err(|e| format!("failed to flush download: {e}"))?;
    Ok(())
}
