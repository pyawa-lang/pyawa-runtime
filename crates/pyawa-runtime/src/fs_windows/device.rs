// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Windows 保留设备名判定（供 `fs_open` 使用）。
//!
//! Windows 把 `NUL`、`CON`、`COM1`… 以及带扩展名的形式（如 `NUL.txt`）解析成设备；
//! 参照对 `open(os.devnull, "w")` 不会对设备做 `CREATE_ALWAYS`／`TRUNCATE_EXISTING`。
//! 这里只判定名字；是否走设备打开由 `fs_open` 决定。

use std::path::{Path, PathBuf};

/// 路径最后一段是否是 Windows 保留设备名（允许带扩展名）。
pub(super) fn is_windows_device_name(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let trimmed = name.trim_end_matches(|c: char| c == ' ' || c == '.');
    let stem = trimmed.split('.').next().unwrap_or(trimmed);
    let upper = stem.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    let bytes = upper.as_bytes();
    bytes.len() == 4
        && (upper.starts_with("COM") || upper.starts_with("LPT"))
        && matches!(bytes[3], b'1'..=b'9')
}

/// 把已解析的绝对路径还原成 Windows 设备路径（`\\.\NUL`）。
///
/// `open(os.devnull)` 的相对名 `nul` 在 chroot 解析后变成 `C:\...\nul`；
/// 该绝对路径在部分 Windows 版本上被当作普通文件，设备语义必须显式用
/// `\\.\` 命名空间保留。
pub(super) fn windows_device_path(path: &Path) -> Option<PathBuf> {
    if !is_windows_device_name(path) {
        return None;
    }
    let name = path.file_name()?.to_str()?;
    Some(PathBuf::from(format!(r"\\.\{}", name)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn recognizes_windows_devices() {
        for name in ["nul", "NUL", "NUL.txt", "con", "COM1", "LPT9.log", "CONIN$"] {
            assert!(is_windows_device_name(Path::new(name)), "{name}");
        }
        for name in ["null", "COM0", "COM10", "nul_list.txt", "aux_file"] {
            assert!(!is_windows_device_name(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn maps_absolute_device_paths_to_device_namespace() {
        assert_eq!(
            windows_device_path(Path::new(r"C:\work\nul")),
            Some(PathBuf::from(r"\\.\nul"))
        );
        assert_eq!(
            windows_device_path(Path::new(r"C:\work\COM1")),
            Some(PathBuf::from(r"\\.\COM1"))
        );
        assert_eq!(windows_device_path(Path::new(r"C:\work\null")), None);
    }
}
