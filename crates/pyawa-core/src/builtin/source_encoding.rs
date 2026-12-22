// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! **PEP 263／PEP 3120 的源码字节解码**（`compile(bytes)`／`exec(bytes)`／源码导入共用）。
//!
//! 口径：BOM 优先；否则只看前两行的 `coding[:=]` 注释；没有声明就按 UTF-8。
//! `utf-8-…` 与 `iso-8859-1-…` 这类历史前缀照参照归一（`get_normal_name`）。
//! 解码后的源码统一做 universal-newlines 归一（`\r\n`／`\r` ⇒ `\n`）。

use crate::executor::ExecError;
use crate::Header;
use crate::Instance;
use core::ptr::NonNull;
use super::compile::syntax_error_at;

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

fn canonical_coding_name(name: &str) -> String {
    let normalized = name.to_ascii_lowercase().replace('_', "-");
    if normalized == "utf-8" || normalized.starts_with("utf-8-") {
        return "utf-8".to_owned();
    }
    if normalized == "latin-1"
        || normalized == "iso-8859-1"
        || normalized == "iso-latin-1"
        || normalized.starts_with("latin-1-")
        || normalized.starts_with("iso-8859-1-")
        || normalized.starts_with("iso-latin-1-")
    {
        return "iso-8859-1".to_owned();
    }
    name.to_owned()
}

/// 前两行的 `coding[:=]` 注释；返回 `(原始编码名, 行号)`。
fn find_coding_cookie(bytes: &[u8]) -> Option<(String, i64)> {
    let mut start = 0usize;
    for line_number in 1..=2 {
        if start >= bytes.len() {
            break;
        }
        let end = bytes[start..]
            .iter()
            .position(|&byte| byte == b'\n')
            .map(|offset| start + offset)
            .unwrap_or(bytes.len());
        let line = &bytes[start..end];
        if let Some(name) = parse_coding_line(line) {
            return Some((name, line_number));
        }
        if end == bytes.len() {
            break;
        }
        start = end + 1;
    }
    None
}

fn parse_coding_line(line: &[u8]) -> Option<String> {
    let mut index = 0usize;
    while index < line.len() && matches!(line[index], b' ' | b'\t' | 0x0c) {
        index += 1;
    }
    if line.get(index) != Some(&b'#') {
        return None;
    }
    let mut cursor = index + 1;
    while cursor + 6 <= line.len() {
        if &line[cursor..cursor + 6] == b"coding" {
            let separator = line.get(cursor + 6).copied();
            if matches!(separator, Some(b':' | b'=')) {
                let mut name_start = cursor + 7;
                while name_start < line.len() && matches!(line[name_start], b' ' | b'\t') {
                    name_start += 1;
                }
                let mut name_end = name_start;
                while name_end < line.len()
                    && (line[name_end].is_ascii_alphanumeric()
                        || matches!(line[name_end], b'-' | b'_' | b'.'))
                {
                    name_end += 1;
                }
                if name_end > name_start {
                    return core::str::from_utf8(&line[name_start..name_end])
                        .ok()
                        .map(str::to_owned);
                }
            }
        }
        cursor += 1;
    }
    None
}

fn line_and_text(bytes: &[u8], index: usize) -> (i64, String) {
    let index = index.min(bytes.len());
    let lineno = 1 + bytes[..index].iter().filter(|&&byte| byte == b'\n').count() as i64;
    let start = bytes[..index]
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map(|position| position + 1)
        .unwrap_or(0);
    let end = bytes[start..]
        .iter()
        .position(|&byte| byte == b'\n')
        .map(|offset| start + offset)
        .unwrap_or(bytes.len());
    (lineno, String::from_utf8_lossy(&bytes[start..end]).into_owned())
}

fn line_text(bytes: &[u8], line_number: i64) -> String {
    let mut current = 1i64;
    for line in bytes.split(|&byte| byte == b'\n') {
        if current == line_number {
            return String::from_utf8_lossy(line).into_owned();
        }
        current += 1;
    }
    String::new()
}

fn normalize_newlines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '\r' {
            if characters.peek() == Some(&'\n') {
                characters.next();
            }
            out.push('\n');
        } else {
            out.push(character);
        }
    }
    out
}

fn str_object_text(instance: &Instance, object: NonNull<Header>) -> String {
    if let Some(text) = instance.text_of(object) {
        return text.to_owned();
    }
    if let Some(bytes) = instance.wtf8_of(object) {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    String::new()
}

fn raised_message(instance: &Instance, error: ExecError) -> String {
    if let ExecError::Raised { exception } = error {
        let message = instance.object_str(exception.get()).unwrap_or_default();
        exception.discard();
        if !message.is_empty() {
            return message;
        }
    }
    "source decoding error".to_owned()
}

/// 解一段**源码字节**（`compile(bytes)`／`exec(bytes)`／文件导入）：失败返回带位置面的
/// `SyntaxError`（由 `compile` 的 `syntax_error_at` 构造）。
pub fn decode_source_bytes(
    instance: &Instance,
    bytes: &[u8],
    filename: &str,
) -> Result<String, ExecError> {
    // BOM 优先；UTF-16／32 带 BOM 时整段交给对应 codec（它自己吃 BOM）。
    let (bom_name, skip): (Option<&'static str>, usize) = if bytes.starts_with(UTF8_BOM) {
        (Some("utf-8"), UTF8_BOM.len())
    } else if bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        (Some("utf-32"), 0)
    } else if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
        (Some("utf-32"), 0)
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        (Some("utf-16"), 0)
    } else if bytes.starts_with(&[0xFF, 0xFE]) {
        (Some("utf-16"), 0)
    } else {
        (None, 0)
    };
    let data = &bytes[skip..];
    // UTF-16／32 的 BOM 决定编码；其原始字节不适合按行扫 cookie。
    let cookie = if matches!(bom_name, Some("utf-16" | "utf-32")) {
        None
    } else {
        find_coding_cookie(data)
    };
    let canonical_cookie = cookie
        .as_ref()
        .map(|(name, _)| canonical_coding_name(name));
    let declared = cookie.is_some() || bom_name.is_some();

    if bom_name == Some("utf-8") {
        if let (Some((_, line_number)), Some(canonical)) = (&cookie, canonical_cookie.as_deref()) {
            if canonical != "utf-8" {
                let message = format!("encoding problem: {canonical} with BOM");
                return Err(syntax_error_at(
                    instance,
                    filename,
                    &message,
                    *line_number,
                    0,
                    0,
                    &line_text(data, *line_number),
                ));
            }
        }
    }

    let decoding = match bom_name {
        Some("utf-16") => "utf-16".to_owned(),
        Some("utf-32") => "utf-32".to_owned(),
        Some("utf-8") => "utf-8".to_owned(),
        None => canonical_cookie.unwrap_or_else(|| "utf-8".to_owned()),
        _ => unreachable!(),
    };
    let payload = if matches!(bom_name, Some("utf-16" | "utf-32")) {
        bytes
    } else {
        data
    };

    if !declared {
        // 默认 UTF-8：非法字节要报参照的 Non-UTF-8 文案（而不是 codec 的异常文本）。
        return match core::str::from_utf8(payload) {
            Ok(text) => Ok(normalize_newlines(text)),
            Err(error) => {
                let index = error.valid_up_to();
                let (lineno, text) = line_and_text(payload, index);
                let byte = payload.get(index).copied().unwrap_or(0);
                let message = format!(
                    "Non-UTF-8 code starting with '\\x{byte:02x}' on line {lineno}, but no encoding declared; see https://peps.python.org/pep-0263/ for details"
                );
                Err(syntax_error_at(instance, filename, &message, lineno, 0, 0, &text))
            }
        };
    }

    // 已声明 UTF-8 时，非法字节仍按参照给行号／行文本（codec 错误文案照旧从 codec 取）。
    if decoding == "utf-8" {
        return match core::str::from_utf8(payload) {
            Ok(text) => Ok(normalize_newlines(text)),
            Err(error) => {
                let index = error.valid_up_to();
                let (lineno, text) = line_and_text(payload, index);
                let message = match instance.decode_with_encoding_and_errors(payload, "utf-8", "strict") {
                    Err(error) => raised_message(instance, error),
                    Ok(decoded) => {
                        instance.release(decoded);
                        "source decoding error".to_owned()
                    }
                };
                Err(syntax_error_at(instance, filename, &message, lineno, 0, 0, &text))
            }
        };
    }

    match instance.decode_with_encoding_and_errors(payload, &decoding, "strict") {
        Ok(decoded) => {
            let text = str_object_text(instance, decoded);
            instance.release(decoded);
            Ok(normalize_newlines(&text))
        }
        Err(error) => {
            let message = raised_message(instance, error);
            Err(syntax_error_at(instance, filename, &message, 1, 0, 0, ""))
        }
    }
}
