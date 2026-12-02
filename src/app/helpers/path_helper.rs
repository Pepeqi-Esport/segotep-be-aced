//! Path helpers for portable vs setup installs (auto-update).

use std::path::{Path, PathBuf};

/// Directory that contains the running executable.
pub fn exe_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "failed to resolve executable directory".to_string())
}

/// True when this build was installed by the setup (Inno), not a portable copy.
pub fn is_setup_install() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let normalized = path_for_windows(&normalize_path(&exe)).to_ascii_lowercase();
    if normalized.contains(r"\program files\") || normalized.contains(r"\program files (x86)\") {
        return true;
    }
    exe_dir()
        .map(|dir| dir.join("unins000.exe").is_file())
        .unwrap_or(false)
}

pub fn normalize_path(path: &Path) -> PathBuf {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
}

pub fn path_for_windows(path: &Path) -> String {
    let mut s = path.display().to_string().replace('/', "\\");
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        s = stripped.to_string();
    }
    s
}
