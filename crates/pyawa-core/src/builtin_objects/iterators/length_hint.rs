// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 内建迭代器的 `__length_hint__`（实例与类型级共用）。

use super::*;

/// 内建序列／字典／集合迭代器的 `__length_hint__`（实例与类型级共用）。
pub(crate) fn iterator_length_hint_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(object) = bound.or_else(|| args.first().copied()) else {
        return Err(instance.raise_builtin_error("TypeError", "__length_hint__() missing self"));
    };
    let name = instance.type_name(instance.type_of(object));
    match name.as_str() {
        "list_iterator" | "tuple_iterator" | "str_ascii_iterator" | "bytes_iterator"
        | "bytearray_iterator" | "set_iterator" => {
            // SAFETY: 类型名已确认，载荷是 IteratorObject。
            let state = unsafe { &*object.as_ptr().cast::<IteratorObject>() };
            if state.is_exhausted() {
                return Ok(instance.new_int(0));
            }
            let remaining = instance
                .length_of(state.target())
                .unwrap_or(0)
                .saturating_sub(state.index());
            Ok(instance.new_int(remaining as i64))
        }
        "list_reverseiterator" | "reversed" => {
            // SAFETY: 同上；index 就是"还剩几个"。
            let state = unsafe { &*object.as_ptr().cast::<IteratorObject>() };
            let remaining = if state.is_exhausted() { 0 } else { state.index() };
            Ok(instance.new_int(remaining as i64))
        }
        "dict_keyiterator" | "dict_valueiterator" | "dict_itemiterator" => {
            // SAFETY: 同上。
            let state = unsafe { &*object.as_ptr().cast::<IteratorObject>() };
            if state.is_exhausted() || state.check_dict_version(instance).is_err() {
                return Ok(instance.new_int(0));
            }
            // SAFETY: target 由 iter 对象持有，且类型已确认是 dict 族。
            let dict = unsafe {
                &*state.target().as_ptr().cast::<crate::builtin_objects::DictObject>()
            };
            let mut position = state.index();
            let mut count = 0i64;
            while let Some((found, _)) = dict.next_live_entry(position) {
                count += 1;
                position = found + 1;
            }
            Ok(instance.new_int(count))
        }
        "iterator" => Ok(instance.retain(instance.not_implemented())),
        "range_iterator" | "longrange_iterator" => {
            // SAFETY: 类型名已确认，载荷是 ItStateObject。
            let state = unsafe { &*object.as_ptr().cast::<crate::builtin_objects::ItStateObject>() };
            let crate::builtin_objects::ItStateKind::Islice {
                start, position, stop, step, ..
            } = state.kind()
            else {
                return Ok(instance.new_int(0));
            };
            let bound = if stop < 0 { i64::MAX } else { start.max(stop) };
            if position >= bound {
                return Ok(instance.new_int(0));
            }
            let mut first = position.max(start);
            let offset = first - start;
            let remainder = offset % step;
            if remainder != 0 {
                first = first.saturating_add(step - remainder);
            }
            let count = if first >= bound {
                0
            } else {
                ((bound - first - 1) / step) + 1
            };
            Ok(instance.new_int(count))
        }
        _ => Err(instance.raise_builtin_error(
            "TypeError",
            &format!("descriptor '__length_hint__' for '{name}' objects doesn't apply"),
        )),
    }
}

