// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `set.discard`／`set.remove` 共用的元素删除路径（round 57）。

use super::*;

/// 集合查找／插入参数的不可哈希检查；`allow_set` 为真时 `set` 参数可按相等匹配已有元素
/// （参照的 `in`／`discard`／`remove` 口径；`add`／`update` 一律拒绝）。
pub(crate) fn check_set_element(
    instance: &Instance,
    item: NonNull<Header>,
    allow_set: bool,
) -> Result<(), ExecError> {
    if let Some((key_name, bad)) = crate::builtin::dict::unhashable_key_type(instance, item) {
        if allow_set {
            let set_type = instance.hot_type(HotId::Set).expect("set 已登记");
            if instance.is_subtype(instance.type_of(item), set_type) {
                return Ok(());
            }
        }
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("cannot use '{key_name}' as a set element (unhashable type: '{bad}')"),
        ));
    }
    Ok(())
}

/// 把用户 `__hash__` 抛出的 `TypeError` 包装成参照的 set element 文案；其余异常原样返回。
pub(crate) fn wrap_set_hash_error(
    instance: &Instance,
    item: NonNull<Header>,
    error: ExecError,
) -> ExecError {
    if let ExecError::Raised { exception } = &error {
        let is_type_error = instance
            .hot_type(HotId::TypeError)
            .is_some_and(|base| instance.is_subtype(instance.type_of(exception.get()), base));
        if is_type_error {
            let message = instance
                .exception_message_of(exception.get())
                .unwrap_or_default();
            let type_name = instance.type_name(instance.type_of(item));
            exception.discard();
            return instance.raise_builtin_error(
                "TypeError",
                &format!("cannot use '{type_name}' as a set element ({message})"),
            );
        }
    }
    error
}

/// set 元素的相等比较：用户覆写 `__eq__` 时走完整协议（可抛异常），否则走值快路。
pub(crate) fn set_elements_equal(
    instance: &Instance,
    left: NonNull<Header>,
    right: NonNull<Header>,
) -> Result<bool, ExecError> {
    if crate::executor::protocol::has_custom_eq(instance, left)
        || crate::executor::protocol::has_custom_eq(instance, right)
    {
        return crate::executor::protocol::equality_public(instance, left, right);
    }
    crate::executor::values::values_equal_public(instance, left, right)
}

/// 删除 `item`；返回它是否原本存在。
pub(crate) fn remove_if_present(
    instance: &Instance,
    set: NonNull<Header>,
    item: NonNull<Header>,
) -> Result<bool, ExecError> {
    let Some(existing) = set_contains(instance, set, item)? else {
        return Ok(false);
    };
    // SAFETY: `set_contains` 已确认这是本实例的存活 set。
    let object = unsafe { &*set.as_ptr().cast::<SetObject>() };
    let removed = match crate::executor::values::key_hash(instance, existing) {
        Some(hash) => object.remove_ptr(existing, hash),
        None => {
            let position = object.position_of(|candidate| candidate == existing);
            position.and_then(|position| object.remove_at(position))
        }
    };
    if let Some(removed) = removed {
        // SAFETY: 被移除的引用原先由本 set 持有。
        unsafe { instance.release_object(removed.as_ptr()) };
    }
    Ok(true)
}

pub(crate) fn set_discard_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let set = bound_set(instance, bound)?;
    let Some(item) = args.first() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.discard() takes exactly one argument (0 given)",
        ));
    };
    let _ = remove_if_present(instance, set, *item)?;
    Ok(instance.retain(instance.singletons().none()))
}

pub(crate) fn set_remove_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let set = bound_set(instance, bound)?;
    let Some(item) = args.first() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.remove() takes exactly one argument (0 given)",
        ));
    };
    if !remove_if_present(instance, set, *item)? {
        // 参照：`KeyError` 的 `args` 就是那个元素（不是空消息）。
        // SAFETY: item 是借用；异常构造添一份引用。
        unsafe { instance.incref_object(item.as_ptr()) };
        let exception = crate::executor::new_exception_with_args(
            instance,
            instance.hot_type(HotId::KeyError).expect("KeyError 已登记"),
            vec![*item],
        );
        return Err(crate::executor::raise(instance, exception));
    }
    Ok(instance.retain(instance.singletons().none()))
}
