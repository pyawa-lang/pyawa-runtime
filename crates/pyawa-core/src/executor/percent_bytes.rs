// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! **bytes／bytearray 的 old-style `%` 格式化**（round 53；`bytes.__mod__`／`bytearray.__mod__`）。
//!
//! 模板是 bytes，结果是 bytes（bytearray 模板给 bytearray）。数值转换复用 `format` 域的
//! `integer_digits`／`float_digits`；`%b`／`%s` 收 bytes-like、memoryview 或 `__bytes__`，
//! `%c` 收 0..256 的整数或单字节，`%a`／`%r` 是 `ascii(obj)` 的字节形态。
use crate::HotId;
use crate::builtin_objects::{
    BytearrayObject, DictObject, memoryview_fields, memoryview_source_bytes,
};
use crate::executor::attribute::attribute_optional;
use crate::executor::call::call_value;
use crate::executor::format::{
    ascii_escape, float_digits, integer_digits, pad_digits_precision, percent_star_precision,
    percent_star_width,
};
use crate::executor::{ExecError, format_star_argument, raise_builtin_with_args_public};
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

fn pad_number_bytes(
    out: &mut Vec<u8>,
    sign: &str,
    prefix: &str,
    digits: &str,
    width: Option<usize>,
    left_align: bool,
    zero: bool,
) {
    let total = sign.len() + prefix.len() + digits.len();
    let fill = width.unwrap_or(0).saturating_sub(total);
    if left_align {
        out.extend_from_slice(sign.as_bytes());
        out.extend_from_slice(prefix.as_bytes());
        out.extend_from_slice(digits.as_bytes());
        out.resize(out.len() + fill, b' ');
    } else if zero {
        out.extend_from_slice(sign.as_bytes());
        out.extend_from_slice(prefix.as_bytes());
        out.resize(out.len() + fill, b'0');
        out.extend_from_slice(digits.as_bytes());
    } else {
        out.resize(out.len() + fill, b' ');
        out.extend_from_slice(sign.as_bytes());
        out.extend_from_slice(prefix.as_bytes());
        out.extend_from_slice(digits.as_bytes());
    }
}

fn pad_text_bytes(out: &mut Vec<u8>, text: &[u8], width: Option<usize>, left_align: bool) {
    let fill = width.unwrap_or(0).saturating_sub(text.len());
    if left_align {
        out.extend_from_slice(text);
        out.resize(out.len() + fill, b' ');
    } else {
        out.resize(out.len() + fill, b' ');
        out.extend_from_slice(text);
    }
}

/// bytes／bytearray（不含 memoryview／`__bytes__`）的载荷。
fn bytes_like_or_memoryview(instance: &Instance, value: NonNull<Header>) -> Option<Vec<u8>> {
    if let Some(bytes) = instance.bytes_like_value(value) {
        return Some(bytes);
    }
    if instance.type_name(instance.type_of(value)) != "memoryview" {
        return None;
    }
    let (source, _format, _itemsize, offset, nbytes) = memoryview_fields(instance, value)?;
    let source_bytes = memoryview_source_bytes(instance, source)?;
    let end = offset.saturating_add(nbytes).min(source_bytes.len());
    if offset > end {
        return Some(Vec::new());
    }
    Some(source_bytes[offset..end].to_vec())
}

/// `%b`／`%s` 的字节参数：bytes-like、memoryview，或调用 `__bytes__`。
fn bytes_argument_value(
    instance: &Instance,
    value: NonNull<Header>,
) -> Result<Option<Vec<u8>>, ExecError> {
    if let Some(bytes) = bytes_like_or_memoryview(instance, value) {
        return Ok(Some(bytes));
    }
    let Some(method) = attribute_optional(instance, value, "__bytes__")? else {
        return Ok(None);
    };
    let outcome = call_value(instance, method, &[], &[]);
    // SAFETY: method 是 attribute_optional 交出的新引用。
    unsafe { instance.release_object(method.as_ptr()) };
    let result = outcome?;
    let converted = bytes_like_or_memoryview(instance, result);
    let result_type = if converted.is_none() {
        Some(instance.type_name(instance.type_of(result)))
    } else {
        None
    };
    // SAFETY: result 是 call_value 交出的新引用。
    unsafe { instance.release_object(result.as_ptr()) };
    if let Some(bytes) = converted {
        return Ok(Some(bytes));
    }
    Err(instance.raise_builtin_error(
        "TypeError",
        &format!(
            "__bytes__ returned non-bytes (type {})",
            result_type.unwrap_or_default()
        ),
    ))
}

/// `a % b` 的 bytes／bytearray 快速路径；不是 bytes 族或用户覆写了 `__mod__` 时返回 `None`。
pub(crate) fn percent_format_bytes_operator(
    instance: &Instance,
    left: NonNull<Header>,
    right: NonNull<Header>,
    opcode: u8,
) -> Option<Result<NonNull<Header>, ExecError>> {
    let ty = instance.type_of(left);
    let bytes_type = instance.hot_type(HotId::Bytes)?;
    let bytearray_type = instance.hot_type(HotId::ByteArray)?;
    let is_bytes = ty == bytes_type || instance.is_subtype(ty, bytes_type);
    let is_bytearray = ty == bytearray_type || instance.is_subtype(ty, bytearray_type);
    if !is_bytes && !is_bytearray {
        return None;
    }
    // 用户子类自己的 `__mod__` 优先（与 `str % x` 的精确快路同口径）。
    if instance.is_user_type_object(ty)
        && instance.type_lookup_owner(ty, "__mod__").is_some()
    {
        return None;
    }
    let template = instance.bytes_like_value(left)?;
    Some(percent_format_bytes(
        instance,
        &template,
        right,
        is_bytearray,
        opcode,
    ))
}

/// `b"..." % x`／`bytearray(b"...") % x` 的方法形态。
pub(crate) fn bytes_mod_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let Some(this) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__mod__' of 'bytes' object needs an argument",
        ));
    };
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("expected 1 argument, got {}", args.len()),
        ));
    }
    let Some(template) = instance.bytes_like_value(this) else {
        return Err(instance.raise_builtin_error("TypeError", "a bytes-like object is required"));
    };
    let ty = instance.type_of(this);
    let bytearray_result = instance
        .hot_type(HotId::ByteArray)
        .is_some_and(|base| instance.is_subtype(ty, base));
    percent_format_bytes(instance, &template, args[0], bytearray_result, 0)
}

fn make_bytes_result(
    instance: &Instance,
    bytes: Vec<u8>,
    bytearray_result: bool,
) -> Result<NonNull<Header>, ExecError> {
    if !bytearray_result {
        return Ok(instance.new_bytes(&bytes));
    }
    let ty = instance
        .hot_type(HotId::ByteArray)
        .ok_or(ExecError::Unsupported {
            opcode: 0,
            what: "bytearray 类型未登记",
        })?;
    Ok(instance
        .alloc(BytearrayObject::new(ty, core::cell::RefCell::new(bytes)))
        .into_raw()
        .cast::<Header>())
}

/// 旧式 bytes 格式化的核心。
pub(crate) fn percent_format_bytes(
    instance: &Instance,
    template: &[u8],
    right: NonNull<Header>,
    bytearray_result: bool,
    opcode: u8,
) -> Result<NonNull<Header>, ExecError> {
    let _ = opcode;
    let right_type = instance.type_of(right);
    let is_tuple_like = instance
        .hot_type(HotId::Tuple)
        .is_some_and(|tuple| instance.is_subtype(right_type, tuple));
    let is_dict_like = instance
        .hot_type(HotId::Dict)
        .is_some_and(|dict| instance.is_subtype(right_type, dict));
    let items: Option<Vec<NonNull<Header>>> = if is_tuple_like {
        instance.tuple_items(right)
    } else {
        None
    };
    let mapping = if is_dict_like { Some(right) } else { None };
    let mut out: Vec<u8> = Vec::new();
    let mut cursor = 0usize;
    let mut argument_index = 0usize;
    let mut mapping_used = false;
    let mut positional_used = false;
    while cursor < template.len() {
        if template[cursor] != b'%' {
            out.push(template[cursor]);
            cursor += 1;
            continue;
        }
        cursor += 1;
        if cursor >= template.len() {
            return Err(instance.raise_builtin_error("ValueError", "incomplete format"));
        }
        if template[cursor] == b'%' {
            out.push(b'%');
            cursor += 1;
            continue;
        }
        let mut key: Option<Vec<u8>> = None;
        if template[cursor] == b'(' {
            cursor += 1;
            let mut depth = 1usize;
            let mut name = Vec::new();
            while cursor < template.len() {
                let byte = template[cursor];
                if byte == b'(' {
                    depth += 1;
                    name.push(byte);
                } else if byte == b')' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    name.push(byte);
                } else {
                    name.push(byte);
                }
                cursor += 1;
            }
            if cursor >= template.len() || depth != 0 {
                return Err(instance.raise_builtin_error("ValueError", "incomplete format key"));
            }
            cursor += 1;
            key = Some(name);
        }
        let (mut left_align, mut plus, mut space, mut alternate, mut zero) =
            (false, false, false, false, false);
        while cursor < template.len() {
            match template[cursor] {
                b'-' => left_align = true,
                b'+' => plus = true,
                b' ' => space = true,
                b'#' => alternate = true,
                b'0' => zero = true,
                _ => break,
            }
            cursor += 1;
        }
        let mut width: Option<usize> = None;
        if cursor < template.len() && template[cursor] == b'*' {
            let number = format_star_argument(instance, &items, right, &mut argument_index)?;
            let (star_width, star_left) = percent_star_width(instance, number)?;
            left_align |= star_left;
            width = Some(star_width);
            cursor += 1;
        } else {
            while cursor < template.len() && template[cursor].is_ascii_digit() {
                let digit = (template[cursor] - b'0') as usize;
                let next = width.unwrap_or(0).saturating_mul(10).saturating_add(digit);
                if next > i32::MAX as usize {
                    return Err(instance.raise_builtin_error("ValueError", "width too big"));
                }
                width = Some(next);
                cursor += 1;
            }
        }
        let mut precision: Option<usize> = None;
        if cursor < template.len() && template[cursor] == b'.' {
            cursor += 1;
            if cursor < template.len() && template[cursor] == b'*' {
                let number = format_star_argument(instance, &items, right, &mut argument_index)?;
                precision = Some(percent_star_precision(instance, number)?);
                cursor += 1;
            } else {
                let mut value = 0u64;
                while cursor < template.len() && template[cursor].is_ascii_digit() {
                    let digit = (template[cursor] - b'0') as u64;
                    value = value.saturating_mul(10).saturating_add(digit);
                    if value > i32::MAX as u64 {
                        return Err(instance.raise_builtin_error("ValueError", "precision too big"));
                    }
                    cursor += 1;
                }
                precision = Some(value as usize);
            }
        }
        while cursor < template.len() && matches!(template[cursor], b'h' | b'l' | b'L') {
            cursor += 1;
        }
        if cursor >= template.len() {
            return Err(instance.raise_builtin_error("ValueError", "incomplete format"));
        }
        let conversion = template[cursor];
        cursor += 1;
        let value: NonNull<Header> = if let Some(key) = &key {
            if positional_used {
                return Err(instance.raise_builtin_error("TypeError", "format requires a mapping"));
            }
            mapping_used = true;
            let Some(mapping) = mapping else {
                return Err(instance.raise_builtin_error("TypeError", "format requires a mapping"));
            };
            let key_object = instance.new_bytes(key);
            let looked_up = instance.dict_lookup_key_checked(mapping, key_object);
            let position = match looked_up {
                Ok(position) => position,
                Err(error) => {
                    // SAFETY: key_object 是本函数持有的新引用。
                    unsafe { instance.release_object(key_object.as_ptr()) };
                    return Err(error);
                }
            };
            match position {
                Some(position) => {
                    // SAFETY: key_object 是本函数持有的新引用。
                    unsafe { instance.release_object(key_object.as_ptr()) };
                    // SAFETY: mapping 是 dict 或子类，布局与 DictObject 相同。
                    let dict = unsafe { &*mapping.as_ptr().cast::<DictObject>() };
                    match dict.entry(position) {
                        Some((_, value)) => value,
                        None => {
                            return Err(instance.raise_builtin_error(
                                "KeyError",
                                "mapping key vanished",
                            ))
                        }
                    }
                }
                None => {
                    // key_object 交给 KeyError 的 args（新引用转移）。
                    return Err(raise_builtin_with_args_public(
                        instance,
                        "KeyError",
                        vec![key_object],
                    ));
                }
            }
        } else {
            if mapping_used {
                return Err(instance.raise_builtin_error("TypeError", "format requires a mapping"));
            }
            positional_used = true;
            match &items {
                Some(items) => *items.get(argument_index).ok_or_else(|| {
                    instance.raise_builtin_error(
                        "TypeError",
                        "not enough arguments for format string",
                    )
                })?,
                None => {
                    if argument_index > 0 {
                        return Err(instance.raise_builtin_error(
                            "TypeError",
                            "not enough arguments for format string",
                        ));
                    }
                    right
                }
            }
        };
        argument_index += 1;
        match conversion {
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' => {
                let conversion_char = conversion as char;
                let base = match conversion {
                    b'o' => 8,
                    b'x' | b'X' => 16,
                    _ => 10,
                };
                let upper = conversion == b'X';
                let (negative, digits) =
                    integer_digits(instance, value, base, upper, conversion_char, base != 10)?;
                let digits = pad_digits_precision(digits, precision);
                let sign = if negative {
                    "-"
                } else if plus {
                    "+"
                } else if space {
                    " "
                } else {
                    ""
                };
                let prefix = if alternate {
                    match conversion {
                        b'x' => "0x",
                        b'X' => "0X",
                        b'o' => "0o",
                        _ => "",
                    }
                } else {
                    ""
                };
                pad_number_bytes(
                    &mut out,
                    sign,
                    prefix,
                    &digits,
                    width,
                    left_align,
                    zero && !left_align,
                );
            }
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' => {
                let body = float_digits(
                    instance,
                    value,
                    conversion as char,
                    precision.unwrap_or(6),
                    alternate,
                    true,
                )?;
                let (sign, digits) = if let Some(rest) = body.strip_prefix('-') {
                    ("-", rest)
                } else if plus {
                    ("+", body.as_str())
                } else if space {
                    (" ", body.as_str())
                } else {
                    ("", body.as_str())
                };
                pad_number_bytes(
                    &mut out,
                    sign,
                    "",
                    digits,
                    width,
                    left_align,
                    zero && !left_align,
                );
            }
            b'c' => {
                let body: Vec<u8> = if let Some(number) = instance.int_of(value) {
                    let Some(small) = number.to_i64() else {
                        return Err(instance.raise_builtin_error(
                            "OverflowError",
                            "%c arg not in range(256)",
                        ));
                    };
                    if !(0..=255).contains(&small) {
                        return Err(instance.raise_builtin_error(
                            "OverflowError",
                            "%c arg not in range(256)",
                        ));
                    }
                    vec![small as u8]
                } else if let Some(bytes) = bytes_argument_value(instance, value)? {
                    if bytes.len() != 1 {
                        return Err(instance.raise_builtin_error(
                            "TypeError",
                            &format!(
                                "%c requires an integer in range(256) or a single byte, not a bytes object of length {}",
                                bytes.len()
                            ),
                        ));
                    }
                    bytes
                } else {
                    let name = instance.type_name(instance.type_of(value));
                    return Err(instance.raise_builtin_error(
                        "TypeError",
                        &format!(
                            "%c requires an integer in range(256) or a single byte, not {name}"
                        ),
                    ));
                };
                let mut body = body;
                if let Some(limit) = precision {
                    body.truncate(limit);
                }
                pad_text_bytes(&mut out, &body, width, left_align);
            }
            b's' | b'b' => {
                let Some(mut body) = bytes_argument_value(instance, value)? else {
                    let name = instance.type_name(instance.type_of(value));
                    return Err(instance.raise_builtin_error(
                        "TypeError",
                        &format!(
                            "%b requires a bytes-like object, or an object that implements __bytes__, not '{name}'"
                        ),
                    ));
                };
                if let Some(limit) = precision {
                    body.truncate(limit);
                }
                pad_text_bytes(&mut out, &body, width, left_align);
            }
            b'a' | b'r' => {
                let repr = instance.object_repr(value)?;
                let mut body = ascii_escape(&repr).into_bytes();
                if let Some(limit) = precision {
                    body.truncate(limit);
                }
                pad_text_bytes(&mut out, &body, width, left_align);
            }
            other => {
                let character = char::from(other);
                return Err(instance.raise_builtin_error(
                    "ValueError",
                    &format!(
                        "unsupported format character '{character}' (0x{other:x}) at index {}",
                        cursor - 1
                    ),
                ));
            }
        }
    }
    if argument_index == 0 {
        let supplied = match &items {
            Some(items) => !items.is_empty(),
            None => true,
        };
        if supplied {
            return Err(instance.raise_builtin_error(
                "TypeError",
                "not all arguments converted during bytes formatting",
            ));
        }
    }
    if positional_used {
        if let Some(items) = &items {
            if argument_index < items.len() {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "not all arguments converted during bytes formatting",
                ));
            }
        }
    }
    make_bytes_result(instance, out, bytearray_result)
}
