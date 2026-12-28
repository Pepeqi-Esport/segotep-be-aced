//! Update metadata from Firebase Remote Config, plus release file downloads.
//!
//! Project settings come from `.env` (`FIREBASE_PROJECT_ID`, `FIREBASE_APP_ID`,
//! `FIREBASE_APP_KEY`), embedded at build time by `build.rs`.

use std::collections::HashMap;
use std::fs::File;
use std::io::{copy, Write};
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

// Remote Config parameter names.
const KEY_VERSION: &str = "version";
const KEY_INSTALLER_X64: &str = "installer_x64_file_url";
const KEY_PORTABLE_X64: &str = "portable_x64_file_url";

#[derive(Deserialize)]
struct RemoteConfigResponse {
    #[serde(default)]
    entries: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppReleaseData {
    pub version: String,
    pub installer_x64_file_url: Option<String>,
    pub portable_x64_file_url: Option<String>,
}

/// Runtime environment first, then the value embedded at build time.
fn setting(key: &str, embedded: Option<&str>) -> Result<String, String> {
    std::env::var(key)
        .ok()
        .as_deref()
        .and_then(nonempty)
        .or_else(|| embedded.and_then(nonempty))
        .ok_or_else(|| format!("update check is not configured: {key} is missing"))
}

fn nonempty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn fetch_remote_config() -> Result<String, String> {
    let project_id = setting("FIREBASE_PROJECT_ID", option_env!("FIREBASE_PROJECT_ID"))?;
    let app_id = setting("FIREBASE_APP_ID", option_env!("FIREBASE_APP_ID"))?;
    let api_key = setting("FIREBASE_APP_KEY", option_env!("FIREBASE_APP_KEY"))?;

    let url = format!(
        "https://firebaseremoteconfig.googleapis.com/v1/projects/{project_id}/namespaces/firebase:fetch"
    );
    let body = serde_json::json!({
        "appId": app_id,
        "appInstanceId": "segotep-be-aced",
        "appVersion": env!("CARGO_PKG_VERSION"),
    });

    // Key goes in a header, not the URL: ureq errors include the URL and are shown in the UI.
    ureq::post(&url)
        .set("Content-Type", "application/json")
        .set("x-goog-api-key", &api_key)
        .timeout(Duration::from_secs(15))
        .send_string(&body.to_string())
        .map_err(|e| format!("update check failed: {e}"))?
        .into_string()
        .map_err(|e| format!("update check failed: {e}"))
}

fn parse_release(body: &str) -> Result<AppReleaseData, String> {
    let response: RemoteConfigResponse =
        serde_json::from_str(body).map_err(|e| format!("invalid update response: {e}"))?;
    let entry = |key: &str| response.entries.get(key).and_then(|v| nonempty(v));

    Ok(AppReleaseData {
        version: entry(KEY_VERSION)
            .ok_or_else(|| format!("Remote Config parameter {KEY_VERSION} is not set"))?,
        installer_x64_file_url: entry(KEY_INSTALLER_X64),
        portable_x64_file_url: entry(KEY_PORTABLE_X64),
    })
}

pub fn fetch_release_detail() -> Result<AppReleaseData, String> {
    parse_release(&fetch_remote_config()?)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_parameters() {
        let body = r#"{
            "entries": {
                "version": " 1.6.0 ",
                "installer_x64_file_url": "https://example.com/setup.exe",
                "portable_x64_file_url": ""
            },
            "state": "UPDATE"
        }"#;
        assert_eq!(
            parse_release(body),
            Ok(AppReleaseData {
                version: "1.6.0".into(),
                installer_x64_file_url: Some("https://example.com/setup.exe".into()),
                portable_x64_file_url: None,
            })
        );
    }

    #[test]
    fn missing_template_is_an_error() {
        assert!(parse_release(r#"{"state": "NO_TEMPLATE"}"#).is_err());
    }

    #[test]
    #[ignore = "requires network and the Firebase settings from .env"]
    fn live_remote_config_has_release() {
        let release = fetch_release_detail().expect("release");
        println!("{release:?}");
    }
}
