// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! **`int.from_bytes`／`bool.from_bytes`**（round 54 从 `int.rs` 独立）：先收 bytes-like／
//! memoryview／`__bytes__`，再收任意可迭代的整数；结果是调用方的类（子类走完整构造协议）。

use crate::HotId;
use crate::bigint::{BigInt, IntValue};
use crate::builtin_objects::{memoryview_fields, memoryview_source_bytes};
use crate::executor::ExecError;
use crate::executor::attribute::attribute_optional;
use crate::executor::call::call_value;
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

/// bytes／bytearray（不含 memoryview／`__bytes__`）的载荷。
fn bytes_like_or_memoryview(instance: &Instance, value: NonNull<Header>) -> Option<Vec<u8>> {
    if let Some(bytes) = instance.bytes_value(value) {
        return Some(bytes.to_vec());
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

/// 源对象交出的字节：bytes-like／memoryview 优先，其次 `__bytes__`；都没有返回 `None`。
fn object_bytes(instance: &Instance, value: NonNull<Header>) -> Result<Option<Vec<u8>>, ExecError> {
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

/// 从字节值构造结果：基类直接出，子类走完整构造协议（`__new__`／`__init__`）。
fn construct_int_result(
    instance: &Instance,
    class: NonNull<crate::TypeObject>,
    value: IntValue,
) -> Result<NonNull<Header>, ExecError> {
    let int_type = instance.hot_type(HotId::Int).expect("int 已登记");
    if class == int_type {
        return Ok(instance.new_int_value(value));
    }
    let value_object = instance.new_int_value(value);
    let outcome = call_value(instance, class.cast::<Header>(), &[value_object], &[]);
    // SAFETY: value_object 是本函数持有的新引用。
    unsafe { instance.release_object(value_object.as_ptr()) };
    outcome
}

/// `bool.from_bytes(bytes, byteorder)`：算 `int.from_bytes` 再取真值、回**单例**。
pub(crate) fn bool_from_bytes_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = int_from_bytes_native(instance, None, args, kwargs)?;
    let truth = instance
        .int_of(value)
        .map(|number| !number.is_zero())
        .unwrap_or(false);
    // SAFETY: value 是 int_from_bytes_native 交出的新引用。
    unsafe { instance.release_object(value.as_ptr()) };
    Ok(instance.retain(instance.singletons().boolean(truth)))
}

/// `int.from_bytes(bytes, byteorder='big', *, signed=False)`。
pub(crate) fn int_from_bytes_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.len() > 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "from_bytes() takes at most 2 positional arguments ({} given)",
                args.len()
            ),
        ));
    }
    for (key, _) in kwargs {
        let name = instance.text_of(*key);
        if name.as_deref() != Some("byteorder") && name.as_deref() != Some("signed") {
            let shown = name
                .map(str::to_owned)
                .unwrap_or_else(|| instance.type_name(instance.type_of(*key)));
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("from_bytes() got an unexpected keyword argument '{shown}'"),
            ));
        }
    }
    let int_type = instance.hot_type(HotId::Int).expect("int 已登记");
    let class = bound
        .and_then(|candidate| instance.as_type(candidate))
        .unwrap_or(int_type);
    let Some(source) = args.first() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "from_bytes() missing required argument 'bytes' (pos 1)",
        ));
    };
    let bytes: Vec<u8> = if let Some(bytes) = object_bytes(instance, *source)? {
        bytes
    } else {
        // 字符串既不是 buffer／`__bytes__` 源，也不是"整数的可迭代"；空串也要拒绝。
        if instance.text_of(*source).is_some() {
            let name = instance.type_name(instance.type_of(*source));
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("cannot convert '{name}' object to bytes"),
            ));
        }
        // **任意可迭代的整数**也收（`Lib/ipaddress.py` 的 map 用法是代表）。
        let inner = instance.iter_object(*source)?;
        let mut elements: Vec<NonNull<Header>> = Vec::new();
        while let Some(value) = instance.advance_iterator(inner)? {
            elements.push(value);
        }
        // SAFETY: inner 由本函数持有 ⇒ 交还实例。
        unsafe { instance.release_object(inner.as_ptr()) };
        let mut collected = Vec::with_capacity(elements.len());
        for element in elements {
            let item = instance.int_of(element).and_then(|value| value.to_i64());
            let kind = item
                .is_none()
                .then(|| instance.type_name(instance.type_of(element)));
            // SAFETY: element 由本函数持有 ⇒ 用完交还实例。
            unsafe { instance.release_object(element.as_ptr()) };
            let Some(item) = item else {
                let name = kind.unwrap_or_else(|| "object".to_owned());
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("'{name}' object cannot be interpreted as an integer"),
                ));
            };
            if !(0..=255).contains(&item) {
                return Err(instance.raise_builtin_error(
                    "ValueError",
                    "bytes must be in range(0, 256)",
                ));
            }
            collected.push(item as u8);
        }
        collected
    };
    // **`byteorder` 缺省 `'big'`**；位置实参与关键字都收。
    let order_argument = args.get(1).copied().or_else(|| {
        kwargs
            .iter()
            .find(|(key, _)| instance.text_of(*key).as_deref() == Some("byteorder"))
            .map(|(_, value)| *value)
    });
    let big_endian = match order_argument {
        None => true,
        Some(value) => {
            let Some(order) = instance.text_of(value) else {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "from_bytes() argument 'byteorder' must be str, not non-str",
                ));
            };
            match order {
                "big" => true,
                "little" => false,
                _ => {
                    return Err(instance.raise_builtin_error(
                        "ValueError",
                        "byteorder must be either 'little' or 'big'",
                    ))
                }
            }
        }
    };
    // `signed=`（默认 `False`）：照 `to_bytes` 那条同一口径判真值。
    let mut signed = false;
    for (key, value_object) in kwargs {
        if instance.text_of(*key).as_deref() == Some("signed") {
            signed = instance.int_value(*value_object) != Some(0)
                && instance.type_of(*value_object) != instance.singletons().none_type();
        }
    }
    if bytes.is_empty() {
        return construct_int_result(instance, class, IntValue::Small(0));
    }
    // 按字节累加（`value = value << 8 | byte`）：大端从头、小端从尾。
    let mut octets = bytes.clone();
    if !big_endian {
        octets.reverse();
    }
    let mut value = BigInt::zero();
    for byte in octets {
        let shifted = value.shl(8).ok_or_else(|| {
            instance.raise_builtin_error("OverflowError", "int.from_bytes: 字节串过长（移位溢出）")
        })?;
        value = shifted.bit_or(&BigInt::from_u64(byte as u64));
    }
    // `signed=True` ⇒ 二进制补码：最高位为 1 时减掉 `2 ** (8 * 长度)`。
    let top_bit = if big_endian {
        bytes[0] & 0x80 != 0
    } else {
        bytes[bytes.len() - 1] & 0x80 != 0
    };
    if signed && top_bit {
        let modulus = BigInt::from_u64(1)
            .shl((bytes.len() as u64) * 8)
            .ok_or_else(|| {
                instance.raise_builtin_error(
                    "OverflowError",
                    "int.from_bytes: 字节串过长（移位溢出）",
                )
            })?;
        value = value.sub(&modulus);
    }
    construct_int_result(instance, class, IntValue::from_big(value))
}
