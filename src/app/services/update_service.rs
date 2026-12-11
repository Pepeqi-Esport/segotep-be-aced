//! App update orchestration (version comparison, download & local install/replace).

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::app::api::updater_api::{self, AppReleaseData};
use crate::app::helpers::path_helper::{is_setup_install, path_for_windows};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateKind {
    Portable,
    Installer,
}

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub download_url: String,
    pub kind: UpdateKind,
}

#[derive(Debug, Clone)]
pub enum UpdateCheckResult {
    UpToDate { current: String },
    Available(UpdateInfo),
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn check_for_update() -> Result<UpdateCheckResult, String> {
    let data = updater_api::fetch_release_detail()?;

    let remote = data.version.trim().trim_start_matches('v');
    let current = current_version().trim().trim_start_matches('v');
    if !is_newer(remote, current) {
        return Ok(UpdateCheckResult::UpToDate {
            current: current.to_string(),
        });
    }

    if let Some((url, kind)) = pick_download(&data) {
        if updater_api::remote_file_available(&url) {
            return Ok(UpdateCheckResult::Available(UpdateInfo {
                version: remote.to_string(),
                download_url: url,
                kind,
            }));
        }
    }

    Ok(UpdateCheckResult::UpToDate {
        current: current.to_string(),
    })
}

fn pick_download(data: &AppReleaseData) -> Option<(String, UpdateKind)> {
    let (portable, installer) = match current_arch() {
        Arch::X64 => (
            nonempty_url(data.windows_x64_portable_file_url.as_deref()),
            nonempty_url(data.windows_x64_installer_file_url.as_deref()),
        ),
        Arch::Arm64 => (
            nonempty_url(data.windows_arm64_portable_file_url.as_deref()),
            nonempty_url(data.windows_arm64_installer_file_url.as_deref()),
        ),
    };

    if is_setup_install() {
        installer.map(|url| (url, UpdateKind::Installer))
    } else {
        portable.map(|url| (url, UpdateKind::Portable))
    }
}

fn nonempty_url(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(ToOwned::to_owned)
}

#[derive(Clone, Copy)]
enum Arch {
    X64,
    Arm64,
}

fn current_arch() -> Arch {
    if cfg!(target_arch = "aarch64") {
        Arch::Arm64
    } else {
        Arch::X64
    }
}

fn parse_semver(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let patch = parts
        .next()
        .unwrap_or("0")
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or("0")
        .parse()
        .unwrap_or(0);
    Some((major, minor, patch))
}

fn is_newer(remote: &str, current: &str) -> bool {
    match (parse_semver(remote), parse_semver(current)) {
        (Some(r), Some(c)) => r > c,
        _ => remote != current && !remote.is_empty(),
    }
}

/// Download the update package and launch the replace/install step.
/// On success, the UI should quit so files can be replaced.
pub fn apply_update(info: &UpdateInfo) -> Result<(), String> {
    let temp_dir = update_temp_dir()?;
    let arch = match current_arch() {
        Arch::X64 => "x64",
        Arch::Arm64 => "arm64",
    };
    let file_name = match info.kind {
        UpdateKind::Portable => format!("segotep-be-aced-portable-{}-{}.exe", info.version, arch),
        UpdateKind::Installer => format!("segotep-be-aced-setup-{}-{}.exe", info.version, arch),
    };
    let download_path = temp_dir.join(file_name);
    updater_api::download_file(&info.download_url, &download_path)?;

    match info.kind {
        UpdateKind::Portable => launch_portable_replace(&download_path)?,
        UpdateKind::Installer => launch_installer(&download_path)?,
    }
    Ok(())
}

fn update_temp_dir() -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("segotep-be-aced-update");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("failed to create temp update dir: {e}"))?;
    Ok(dir)
}

fn launch_installer(installer: &Path) -> Result<(), String> {
    let installer_path = path_for_windows(installer);
    let ps = format!(
        "Start-Process -FilePath '{}' -Verb RunAs",
        installer_path.replace('\'', "''")
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
        .status()
        .map_err(|e| format!("failed to launch installer: {e}"))?;

    if !status.success() {
        Command::new(installer)
            .spawn()
            .map_err(|e| format!("failed to launch installer: {e}"))?;
    }
    Ok(())
}

fn launch_portable_replace(new_exe: &Path) -> Result<(), String> {
    if is_setup_install() {
        return Err(
            "This install was set up with the installer. Use the setup package to update.".into(),
        );
    }

    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let script = update_temp_dir()?.join("segotep-be-aced-apply-update.cmd");
    let new_path = path_for_windows(new_exe);
    let old_path = path_for_windows(&current_exe);
    let script_body = format!(
        "@echo off\r\n\
         setlocal\r\n\
         ping 127.0.0.1 -n 3 >nul\r\n\
         copy /Y \"{new_path}\" \"{old_path}\" >nul\r\n\
         if errorlevel 1 (\r\n\
           ping 127.0.0.1 -n 2 >nul\r\n\
           copy /Y \"{new_path}\" \"{old_path}\" >nul\r\n\
         )\r\n\
         start \"\" \"{old_path}\"\r\n\
         del \"%~f0\"\r\n"
    );
    std::fs::write(&script, script_body)
        .map_err(|e| format!("failed to write update script: {e}"))?;

    let launch = format!("start \"\" /MIN \"{}\"", path_for_windows(&script));
    Command::new("cmd")
        .args(["/C", &launch])
        .spawn()
        .map_err(|e| format!("failed to start update script: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_version_detection() {
        assert!(is_newer("1.2.0", "1.1.1"));
        assert!(!is_newer("1.1.1", "1.1.1"));
        assert!(!is_newer("1.0.9", "1.1.1"));
    }
}
