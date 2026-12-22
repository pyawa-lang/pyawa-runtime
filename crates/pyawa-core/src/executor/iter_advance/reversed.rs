// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 反向迭代器与 `collections.deque` 迭代器的推进分支（round 41 从 `next.rs` 拆出）。
use super::*;

/// `list_reverseiterator` 的推进分支。
///
/// **round 41**：补"列表在迭代中缩短 ⇒ 永久耗尽"（参照口径：剩下要取的数目大于当前
/// 长度 ⇒ 报告 0 并停止；之后即使列表再增长也不再复活）。`append` 不影响已存 index，
/// 所以追加的元素自然被忽略。
pub(crate) fn advance_list_reverseiterator(instance: &Instance, iterator: NonNull<Header>, _opcode: u8) -> Result<Option<NonNull<Header>>, ExecError> {
    // **反向遍历**：`index` 存"**下一个要取的下标 ＋ 1**" ⇒ `0` ＝ 取完。
    // SAFETY: 类型身份刚确认。
    let state = unsafe { &*iterator.as_ptr().cast::<IteratorObject>() };
    if state.is_exhausted() {
        return Ok(None);
    }
    let index = state.index.get();
    if index == 0 {
        return Ok(None);
    }
    // SAFETY: target 由本对象持有一份引用，存活。
    let target = state.target;
    let list = unsafe { &*target.as_ptr().cast::<crate::builtin_objects::ListObject>() };
    // **缩短后不再有剩余项**（列表只会保留到当前长度；追加项被忽略）。
    if index > list.len() {
        state.mark_exhausted();
        return Ok(None);
    }
    let Some(value) = list.item(index - 1) else {
        state.mark_exhausted();
        return Ok(None);
    };
    state.index.set(index - 1);
    // SAFETY: value 由列表持有，这里新增一份引用交给调用方。
    unsafe { instance.incref_object(value.as_ptr()) };
    Ok(Some(value))
}

/// `_deque_iterator` 的推进分支（round 41）：逐项读 `DequeObject`，并检测长度变化。
pub(crate) fn advance_deque_iterator(
    instance: &Instance,
    iterator: NonNull<Header>,
    _opcode: u8,
) -> Result<Option<NonNull<Header>>, ExecError> {
    // SAFETY: 类型身份刚确认，载荷是 IteratorObject。
    let state = unsafe { &*iterator.as_ptr().cast::<IteratorObject>() };
    if state.is_exhausted() {
        return Ok(None);
    }
    let target = state.target();
    // SAFETY: 迭代器持有 target；类型已确认是 deque 族。
    let deque = unsafe { &*target.as_ptr().cast::<crate::builtin_objects::DequeObject>() };
    if state.version_changed(deque.version()) {
        state.mark_exhausted();
        return Err(instance.raise_builtin_error(
            "RuntimeError",
            "deque mutated during iteration",
        ));
    }
    let index = state.index.get();
    let Some(value) = deque.item(index) else {
        state.mark_exhausted();
        return Ok(None);
    };
    // SAFETY: value 由 deque 持有，这里新增一份引用交给调用方。
    unsafe { instance.incref_object(value.as_ptr()) };
    state.index.set(index + 1);
    Ok(Some(value))
}

/// `_deque_reverse_iterator` 的推进分支（round 41）：`index` 是"剩余个数"，
/// 从长度向 0 递减；同样先做长度变化守卫。
pub(crate) fn advance_deque_reverse_iterator(
    instance: &Instance,
    iterator: NonNull<Header>,
    _opcode: u8,
) -> Result<Option<NonNull<Header>>, ExecError> {
    // SAFETY: 类型身份刚确认，载荷是 IteratorObject。
    let state = unsafe { &*iterator.as_ptr().cast::<IteratorObject>() };
    if state.is_exhausted() {
        return Ok(None);
    }
    let index = state.index.get();
    if index == 0 {
        return Ok(None);
    }
    let target = state.target();
    // SAFETY: 迭代器持有 target；类型已确认是 deque 族。
    let deque = unsafe { &*target.as_ptr().cast::<crate::builtin_objects::DequeObject>() };
    if state.version_changed(deque.version()) {
        state.mark_exhausted();
        return Err(instance.raise_builtin_error(
            "RuntimeError",
            "deque mutated during iteration",
        ));
    }
    let next_index = index - 1;
    let Some(value) = deque.item(next_index) else {
        state.mark_exhausted();
        return Ok(None);
    };
    // SAFETY: value 由 deque 持有，这里新增一份引用交给调用方。
    unsafe { instance.incref_object(value.as_ptr()) };
    state.index.set(next_index);
    Ok(Some(value))
}

/// `reversed` 的推进分支（从 `advance_iterator` 原样搬来）。
pub(crate) fn advance_reversed(instance: &Instance, iterator: NonNull<Header>, _opcode: u8) -> Result<Option<NonNull<Header>>, ExecError> {
        // **通用反向迭代** ✓（第 727 轮）：序列协议 `x[index]` ✓；`index` 是"下一个要取的下标 ＋ 1" ✓。
        // SAFETY: 类型身份刚确认。
        let state = unsafe { &*iterator.as_ptr().cast::<IteratorObject>() };
        let index = state.index.get();
        if index == 0 {
            return Ok(None);
        }
        state.index.set(index - 1);
        let target = state.target;
        let key = instance.new_int((index - 1) as i64);
        // **`x[i]` 的同一处实现** ✓（内建序列与 `__getitem__` 都认 ✓）。
        let result = crate::executor::subscript::subscript_read(instance, target, key);
        release(instance, key);
        return result.map(Some);
}

