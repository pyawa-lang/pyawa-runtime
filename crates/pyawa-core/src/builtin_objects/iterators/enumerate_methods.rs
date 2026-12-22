// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `enumerate` 的实例方法面（round 51；放进类型字典，子类 `class E(enumerate)` 可继承）。
use super::*;

/// `enumerate.__iter__()`：迭代器返回自身（`iter(e) is e`）。
pub fn enumerate_iter_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let Some(iterator) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "__iter__() 需要 enumerate 实例",
        ));
    };
    Ok(instance.retain(iterator))
}

/// `enumerate.__next__()`：直接推进枚举状态；耗尽时交 `StopIteration`。
///
/// 子类（非专用迭代器类型）走 `__next__` 协议时会到这里；父类实例仍由专用快路推进。
pub fn enumerate_next_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let Some(iterator) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "__next__() 需要 enumerate 实例",
        ));
    };
    match crate::executor::iter_advance::advance_enumerate(instance, iterator, 0, 0)? {
        Some(value) => Ok(value),
        None => Err(instance.raise_builtin_error("StopIteration", "")),
    }
}

/// `enumerate.__reduce__()`：`(type(self), (inner_iterator, current_index))`（照参照实测）。
///
/// `inner_iterator` 与 `index` 都是枚举对象自己持有的引用 ⇒ 构造结果时各加一份；类型对象
/// 取 `type_of(self)`（子类 pickling 也会保留子类身份）。
pub fn enumerate_reduce_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let Some(iterator) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "__reduce__() 需要 enumerate 实例",
        ));
    };
    // SAFETY: 绑定的是本类型的存活对象。
    let state = unsafe { &*iterator.as_ptr().cast::<crate::builtin_objects::ItStateObject>() };
    let crate::builtin_objects::ItStateKind::Enumerate { inner, index } = state.kind() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "enumerate 的状态不是 Enumerate",
        ));
    };
    let class = instance.type_of(iterator);
    // SAFETY: 三份新增引用交给 tuple；原对象仍各自持有自己的一份。
    unsafe {
        instance.incref_object(class.cast::<Header>().as_ptr());
        instance.incref_object(inner.as_ptr());
        instance.incref_object(index.as_ptr());
    }
    let args = instance.new_tuple(vec![inner, index]);
    Ok(instance.new_tuple(vec![class.cast::<Header>(), args]))
}
