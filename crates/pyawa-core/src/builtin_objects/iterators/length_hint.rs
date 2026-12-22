// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 内建迭代器的 `__length_hint__`（实例与类型级共用）。

use super::*;

/// 给一个迭代器类型挂上**类型级** `__length_hint__`（round 41；惰性创建的
/// `dict_valueiterator`／`dict_itemiterator` 也要走同一处）。
pub(crate) fn install_iterator_length_hint(instance: &Instance, ty: NonNull<crate::TypeObject>) {
    let Some(builtin_function_type) = instance.hot_type(HotId::BuiltinFunctionOrMethod) else {
        return;
    };
    let native = instance.alloc(crate::BuiltinFunctionObject::new(
        builtin_function_type,
        "__length_hint__",
        core::cell::Cell::new(iterator_length_hint_native as crate::NativeFn),
    ));
    instance.set_type_attribute(ty, "__length_hint__", native.into_raw().cast::<Header>());
}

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
        | "bytearray_iterator" | "_deque_iterator" => {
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
        "set_iterator" => {
            // SAFETY: 同上。
            let state = unsafe { &*object.as_ptr().cast::<IteratorObject>() };
            if state.is_exhausted() {
                return Ok(instance.new_int(0));
            }
            let length = instance.length_of(state.target()).unwrap_or(0);
            // **set 的长度守卫**（round 41）：参照的 `operator.length_hint` 在集合被改动后
            // 先给 0（不改变迭代器状态；下一次 `next` 才报 RuntimeError 并永久耗尽）。
            if state.length_changed(length) {
                return Ok(instance.new_int(0));
            }
            let remaining = length.saturating_sub(state.index());
            Ok(instance.new_int(remaining as i64))
        }
        "list_reverseiterator" => {
            // SAFETY: 同上；index 是剩余个数。列表缩短后剩余数归 0（与推进分支一致）。
            let state = unsafe { &*object.as_ptr().cast::<IteratorObject>() };
            if state.is_exhausted() {
                return Ok(instance.new_int(0));
            }
            let index = state.index();
            let length = instance.length_of(state.target()).unwrap_or(index);
            let remaining = if index > length { 0 } else { index };
            Ok(instance.new_int(remaining as i64))
        }
        "reversed" => {
            // SAFETY: 同上；参照的通用反向迭代器每次 `__length_hint__` 都会问目标的长度
            // （`test_enumerate` 的 `SeqWithWeirdLen` 就是靠第二次 `__len__` 抛错）。
            let state = unsafe { &*object.as_ptr().cast::<IteratorObject>() };
            if state.is_exhausted() {
                return Ok(instance.new_int(0));
            }
            let index = state.index();
            let Some(length) = instance.length_with_protocol(state.target())? else {
                return Ok(instance.new_int(index as i64));
            };
            let remaining = if index > length { 0 } else { index };
            Ok(instance.new_int(remaining as i64))
        }
        "_deque_reverse_iterator" => {
            // SAFETY: 同上；index 是剩余个数。
            let state = unsafe { &*object.as_ptr().cast::<IteratorObject>() };
            let remaining = if state.is_exhausted() { 0 } else { state.index() };
            Ok(instance.new_int(remaining as i64))
        }
        "repeat" => {
            // SAFETY: 类型名已确认，载荷是 ItStateObject。
            let state = unsafe { &*object.as_ptr().cast::<crate::builtin_objects::ItStateObject>() };
            let crate::builtin_objects::ItStateKind::Repeat { remaining, .. } = state.kind() else {
                return Ok(instance.new_int(0));
            };
            if remaining < 0 {
                return Err(instance.raise_builtin_error("TypeError", "len() of unsized object"));
            }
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

