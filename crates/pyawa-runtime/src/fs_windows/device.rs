// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Windows 保留设备名判定（供 `fs_open` 使用）。
//!
//! Windows 把 `NUL`、`CON`、`COM1`… 以及带扩展名的形式（如 `NUL.txt`）解析成设备；
//! 参照对 `open(os.devnull, "w")` 不会对设备做 `CREATE_ALWAYS`／`TRUNCATE_EXISTING`。
//! 这里只判定名字；是否走设备打开由 `fs_open` 决定。

use std::path::Path;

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
}
