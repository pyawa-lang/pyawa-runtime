// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
/// **`reversed(<list>)`** ✓（第 227 轮）：给一个 **`list_reverseiterator`** ✓
///（`Lib/_collections_abc.py:75` 要 `type(iter(reversed([])))` ✓）。
///
/// **如实说** ✗：目前只接线 **`list`** ✓（`tuple`／`str`／`range` 一族随后补 ✓ —— 参照给的是**别的**类型名 ✓）。
pub fn reversed_new(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error("TypeError", "reversed() takes no keyword arguments"));
    }
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("reversed expected 1 argument, got {}", args.len()),
        ));
    }
    let target = args[0];
    // ① **`__reversed__` 优先** ✓（参照口径 ✓：`list`／`dict` 一族自己有它就先用 ✓）。
    if let Some(method) = crate::executor::attribute::attribute_optional(instance, target, "__reversed__")? {
        let result = crate::executor::call::call_value(instance, method, &[], &[]);
        // SAFETY: method 是新引用。
        unsafe { instance.release_object(method.as_ptr()) };
        return result;
    }
    // ③ **`dict` 的键反向** ✓（参照的口径：`dict.__reversed__` ✓）：先取键列表，再**惰性**反向 ✓
    //（`subscript_read(dict, 0)` 是按键查值 ✗，不能走序列协议 ✓）。
    if instance.type_name(instance.type_of(target)) == "dict" {
        // SAFETY: 类型身份刚确认。
        let entries = unsafe { &*target.as_ptr().cast::<DictObject>() }.entries();
        // `new_list` **吃掉**每项引用 ⇒ 各 retain 一份 ✓。
        let items: Vec<NonNull<Header>> = entries
            .iter()
            .map(|(key, _)| instance.retain(*key))
            .collect();
        let list = instance.new_list(items);
        let ty = instance.hot_type(HotId::Reversed).ok_or(crate::ExecError::Unsupported {
            opcode: 0,
            what: "reversed 类型未登记",
        })?;
        // SAFETY: list 是本函数刚造的（新引用 ✓）⇒ 交给迭代器持有 ✓（不必再 incref ✓）。
        let length = unsafe { &*list.as_ptr().cast::<ListObject>() }.items().len();
        let iterator = instance.alloc(IteratorObject::new(ty, list, core::cell::Cell::new(length)));
        return Ok(iterator.into_raw().cast::<Header>());
    }
    // **`collections.deque`**（round 41）：参照的 `reversed(d)` 走 `deque.__reversed__` ⇒
    // `collections._deque_reverse_iterator`。本层把 `__reversed__` 做成**属性面**上的方法还需
    // 一步，先把反向迭代器类型接上（`__reversed__` 的显式方法随后补）。
    if instance
        .hot_type(HotId::Deque)
        .is_some_and(|base| instance.is_subtype(instance.type_of(target), base))
    {
        return Ok(instance.new_deque_iterator(target, true));
    }
    if let Some(iterator) = reversed_range_iterator(instance, target)? {
        return Ok(iterator);
    }
    // ② **序列协议** ✓（`__len__` ＋ `__getitem__` ⇒ 通用惰性反向迭代器 ✓：tuple／str／range／bytes／自定义 ✓）。
    // 长度走 **`len()` 的同一处实现** ✓（`length_with_protocol` ✓：内建槽与 `__len__` 都认 ✓）。
    let builtin_sequence = matches!(
        instance.type_name(instance.type_of(target)).as_str(),
        "tuple" | "list" | "str" | "range" | "bytes" | "bytearray"
    );
    let has_getitem = match crate::executor::attribute::attribute_optional(instance, target, "__getitem__")? {
        Some(method) => {
            // SAFETY: method 是新引用；只问存在性，不留底层对象。
            unsafe { instance.release_object(method.as_ptr()) };
            true
        }
        None => false,
    };
    let length = instance.length_with_protocol(target).ok().flatten();
    let Some(length) = length.filter(|_| builtin_sequence || has_getitem) else {
        let name = instance.type_name(instance.type_of(target));
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("'{name}' object is not reversible"),
        ));
    };
    let ty = instance.hot_type(HotId::Reversed).ok_or(crate::ExecError::Unsupported {
        opcode: 0,
        what: "reversed 类型未登记",
    })?;
    // SAFETY: 迭代器对象要**自己那一份**引用。
    unsafe { instance.incref_object(target.as_ptr()) };
    let iterator = instance.alloc(IteratorObject::new(ty, target, core::cell::Cell::new(length)));
    Ok(iterator.into_raw().cast::<Header>())
}

/// `reversed(range)` 专用路径（round 51）：构造倒序的 range 再取迭代器 ⇒ 类型与
/// `iter(range)` 相同（`range_iterator`），与参照一致；算术溢出时回退到通用序列协议。
fn reversed_range_iterator(
    instance: &Instance,
    target: NonNull<Header>,
) -> Result<Option<NonNull<Header>>, crate::ExecError> {
    if instance.type_name(instance.type_of(target)) != "range" {
        return Ok(None);
    }
    let Some(range) = crate::builtin_objects::range_payload(instance, target) else {
        return Ok(None);
    };
    if range.long_range() {
        return Ok(None);
    }
    let count = range.count();
    let (start, stop, step) = if count == 0 {
        (0, 0, 1)
    } else {
        let Some(last) = (count - 1)
            .checked_mul(range.step())
            .and_then(|offset| range.start().checked_add(offset))
        else {
            return Ok(None);
        };
        let Some(stop) = range.start().checked_sub(range.step()) else {
            return Ok(None);
        };
        let Some(step) = range.step().checked_neg() else {
            return Ok(None);
        };
        (last, stop, step)
    };
    let reversed = crate::builtin_objects::new_range(instance, start, stop, step, false);
    let iterator = match crate::builtin_objects::range_iter_native(
        instance,
        Some(reversed),
        &[],
        &[],
    ) {
        Ok(iterator) => iterator,
        Err(error) => {
            // SAFETY: reversed 是本函数持有的新引用。
            unsafe { instance.release_object(reversed.as_ptr()) };
            return Err(error);
        }
    };
    // SAFETY: reversed 是本函数持有的新引用（迭代器不持有它）。
    unsafe { instance.release_object(reversed.as_ptr()) };
    Ok(Some(iterator))
}
