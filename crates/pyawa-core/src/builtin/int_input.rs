// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `int()` 的输入文本／buffer／radix 解析（round 56 从 `int.rs` 拆出）。

use crate::builtin_objects::{decimal_digit, memoryview_fields, memoryview_source_bytes};
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

/// `str`／`str` 子类的文本；孤立代理用有损文本，让解析按非法字面量处理（报错仍用原对象 repr）。
pub(crate) fn str_text_source(instance: &Instance, object: NonNull<Header>) -> Option<String> {
    if !instance.is_str_object(object) {
        return None;
    }
    if let Some(text) = instance.text_of(object) {
        return Some(text.to_owned());
    }
    instance.wtf8_of(object).map(crate::wtf8::to_string_lossy)
}

/// 单参 `int()` 的 bytes-like／memoryview／array 源（array 走 Python 可见的 `tobytes`）。
pub(crate) fn bytes_like_source(
    instance: &Instance,
    object: NonNull<Header>,
) -> Result<Option<Vec<u8>>, crate::ExecError> {
    if let Some(bytes) = instance.bytes_like_value(object) {
        return Ok(Some(bytes));
    }
    if let Some((source, _format, _itemsize, offset, nbytes)) = memoryview_fields(instance, object) {
        if let Some(source_bytes) = memoryview_source_bytes(instance, source) {
            let end = offset.saturating_add(nbytes).min(source_bytes.len());
            return Ok(Some(if offset <= end {
                source_bytes[offset..end].to_vec()
            } else {
                Vec::new()
            }));
        }
    }
    if let Some(array_type) = instance.type_named("array") {
        if instance.is_subtype(instance.type_of(object), array_type) {
            let Some(method) =
                crate::executor::attribute::attribute_optional(instance, object, "tobytes")?
            else {
                return Ok(None);
            };
            let outcome = crate::executor::call::call_value(instance, method, &[], &[]);
            // SAFETY: method 是 attribute_optional 交出的新引用。
            unsafe { instance.release_object(method.as_ptr()) };
            let result = outcome?;
            let bytes = instance.bytes_like_value(result);
            // SAFETY: result 是 call_value 交出的新引用。
            unsafe { instance.release_object(result.as_ptr()) };
            return Ok(bytes);
        }
    }
    Ok(None)
}

/// `invalid literal for int() with base N: <原对象 repr>`。
pub(crate) fn invalid_literal(
    instance: &Instance,
    object: NonNull<Header>,
    base: i64,
) -> Result<crate::ExecError, crate::ExecError> {
    let repr = instance.object_repr(object)?;
    Ok(instance.raise_builtin_error(
        "ValueError",
        &format!("invalid literal for int() with base {base}: {repr}"),
    ))
}

/// `int(text, base)` 的解析 ✓（第 601 轮）：空白／正负号／前缀／下划线都按参照实测处理 ✓。
pub(crate) fn parse_radix(
    text: &str,
    base: i64,
    allow_unicode: bool,
) -> Option<(crate::bigint::BigInt, u32, usize)> {
    let trimmed = text.trim_matches(|character: char| {
        if allow_unicode {
            character.is_whitespace()
        } else {
            character.is_ascii_whitespace()
        }
    });
    let (negative, rest) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    let lowered = rest.to_ascii_lowercase();
    let (digits, radix, prefixed) = if base == 0 {
        if let Some(rest) = lowered.strip_prefix("0x") {
            (rest.to_owned(), 16u32, true)
        } else if let Some(rest) = lowered.strip_prefix("0o") {
            (rest.to_owned(), 8, true)
        } else if let Some(rest) = lowered.strip_prefix("0b") {
            (rest.to_owned(), 2, true)
        } else {
            (lowered, 10, false)
        }
    } else {
        let prefix = match base {
            2 => Some("0b"),
            8 => Some("0o"),
            16 => Some("0x"),
            _ => None,
        };
        match prefix.and_then(|prefix| lowered.strip_prefix(prefix)) {
            Some(stripped) => (stripped.to_owned(), base as u32, true),
            None => (lowered, base as u32, false),
        }
    };
    if digits.is_empty()
        || digits.ends_with('_')
        || digits.contains("__")
        || (digits.starts_with('_') && !prefixed)
    {
        return None;
    }
    let mut logical = String::with_capacity(digits.len());
    for character in digits.chars() {
        if character == '_' {
            continue;
        }
        if character.is_ascii() {
            logical.push(character);
        } else if allow_unicode {
            let digit = decimal_digit(character, true)?;
            logical.push(char::from(b'0' + digit as u8));
        } else {
            return None;
        }
    }
    if logical.is_empty() {
        return None;
    }
    // base 0 的无前缀十进制只允许"全零"或非零开头（`000` 收，`010` 拒）。
    if base == 0 && !prefixed && logical.starts_with('0') && logical.chars().any(|c| c != '0') {
        return None;
    }
    let digit_count = logical.chars().count();
    let value = crate::bigint::BigInt::from_str_radix(&logical, radix)?;
    Some((if negative { value.neg() } else { value }, radix, digit_count))
}
