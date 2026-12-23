// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
/// 类型级 `set.copy`／`frozenset.copy`（`copy.copy(set)` 的 `cls.copy(x)` 路径）。
pub fn set_copy_type_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "copy() takes no keyword arguments",
        ));
    }
    let (this, rest) = match bound {
        Some(this) => (this, args),
        None => match args.split_first() {
            Some((this, rest)) => (*this, rest),
            None => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "descriptor 'copy' of 'set' object needs an argument",
                ))
            }
        },
    };
    if !rest.is_empty() {
        return Err(instance.raise_builtin_error("TypeError", "set.copy() takes no arguments"));
    }
    set_copy_native(instance, Some(this), &[], &[])
}

/// set/frozenset 的 reduce 形状：`(类型, (元素列表,), 实例字典或 None)`（参照实测）。
pub(crate) fn set_reduce_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let set = bound_set(instance, bound)?;
    let mut items: Vec<NonNull<Header>> = Vec::new();
    for item in instance.set_items(set).unwrap_or_default() {
        items.push(instance.retain(item));
    }
    let items = instance.new_list(items);
    let args = instance.new_tuple(vec![items]);
    let class = instance.retain(instance.type_of(set).cast::<Header>());
    let state = match crate::builtin::object::object_getstate_native(instance, Some(set), &[], &[]) {
        Ok(state) => state,
        Err(error) => {
            instance.release(args);
            instance.release(class);
            return Err(error);
        }
    };
    let state = if instance.dict_entries(state).is_some_and(|entries| entries.is_empty()) {
        instance.release(state);
        instance.new_none()
    } else {
        state
    };
    Ok(instance.new_tuple(vec![class, args, state]))
}

/// `__reduce_ex__(protocol)`：set 的协议结果不随 protocol 变化（参照 3/4 同为 3 元组）。
pub(crate) fn set_reduce_ex_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    set_reduce_native(instance, bound, &[], &[])
}

/// `set` 的 `__init__` 解析到 `object.__init__`（或其自身没有自定义 `__init__`）时为真。
pub(crate) fn set_init_is_default(
    instance: &Instance,
    ty: NonNull<crate::TypeObject>,
) -> bool {
    let default_init = instance
        .hot_type(HotId::Object)
        .and_then(|object| instance.type_lookup(object, "__init__"));
    instance
        .type_lookup(ty, "__init__")
        .map_or(true, |found| Some(found) == default_init)
}

/// `set.__init__(self, iterable=…)`：先清空，再按参照把实参收进集合（类型构造路径仍走 `set_new`）。
pub(crate) fn set_init_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error("TypeError", "set() takes no keyword arguments"));
    }
    let (this, rest) = set_method_receiver(instance, bound, args, "__init__")?;
    if rest.len() > 1 {
        let name = instance.type_name(instance.type_of(this));
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("{name} expected at most 1 argument, got {}", rest.len()),
        ));
    }
    // SAFETY: `this` 是 set_getattr 交来的本类型 set。
    unsafe { set_clear(this.as_ptr(), instance) };
    if rest.is_empty() {
        return Ok(instance.retain(instance.singletons().none()));
    }
    set_update_native(instance, Some(this), &rest, &[])
}

/// 构造前检查：参数个数，以及精确 frozenset 接收精确 frozenset 时的同一对象。
pub(crate) fn set_new_precheck(
    instance: &Instance,
    class: NonNull<crate::TypeObject>,
    args: &[NonNull<Header>],
) -> Result<Option<NonNull<Header>>, ExecError> {
    if args.len() > 1 {
        let name = instance.type_name(class);
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("{name} expected at most 1 argument, got {}", args.len()),
        ));
    }
    if let Some(frozen) = instance.hot_type(HotId::FrozenSet) {
        if class == frozen {
            if let Some(source) = args.first() {
                if instance.type_of(*source) == frozen {
                    return Ok(Some(instance.retain(*source)));
                }
            }
        }
    }
    Ok(None)
}

/// 按接收者类型造结果集：frozenset 接收者返回 frozenset，其余返回 set。
pub(crate) fn set_result_with_type(
    instance: &Instance,
    receiver: NonNull<Header>,
    items: Vec<NonNull<Header>>,
) -> NonNull<Header> {
    let receiver_type = instance.type_of(receiver);
    let is_frozen = instance
        .hot_type(HotId::FrozenSet)
        .is_some_and(|frozen| instance.is_subtype(receiver_type, frozen));
    if is_frozen {
        let frozen_type = instance
            .hot_type(HotId::FrozenSet)
            .expect("frozenset 在引导期已登记");
        let object = instance.alloc(SetObject::new(
            frozen_type,
            core::cell::RefCell::new(items),
        ));
        object.into_raw().cast::<Header>()
    } else {
        instance.new_set(items)
    }
}

/// 把一个可迭代对象收成临时 set（去重；不可哈希由 `set_insert` 拒绝）；调用方负责 release。
fn collect_other_set(
    instance: &Instance,
    argument: NonNull<Header>,
    unhashable_type_message: bool,
) -> Result<NonNull<Header>, ExecError> {
    let items = collect_iterable_owned(instance, argument)?;
    let other = instance.new_set(Vec::new());
    let mut iter = items.into_iter();
    while let Some(item) = iter.next() {
        if unhashable_type_message {
            if let Some((_key_name, bad)) =
                crate::builtin::dict::unhashable_key_type(instance, item)
            {
                instance.release(item);
                for remaining in iter {
                    instance.release(remaining);
                }
                instance.release(other);
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("unhashable type: '{bad}'"),
                ));
            }
            if let Err(error) =
                crate::executor::values::key_hash_checked(instance, item)
            {
                instance.release(item);
                for remaining in iter {
                    instance.release(remaining);
                }
                instance.release(other);
                return Err(error);
            }
        }
        if let Err(error) = set_insert(instance, other, item) {
            for remaining in iter {
                instance.release(remaining);
            }
            instance.release(other);
            return Err(error);
        }
    }
    Ok(other)
}

/// `set.intersection(other, …)`：结果类型与顺序跟随接收者。
pub(crate) fn set_intersection_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.intersection() takes no keyword arguments",
        ));
    }
    let (this, rest) = set_method_receiver(instance, bound, args, "intersection")?;
    let mut others: Vec<NonNull<Header>> = Vec::new();
    for argument in &rest {
        match collect_other_set(instance, *argument, true) {
            Ok(other) => others.push(other),
            Err(error) => {
                for other in others {
                    instance.release(other);
                }
                return Err(error);
            }
        }
    }
    let mut kept: Vec<NonNull<Header>> = Vec::new();
    for item in instance.set_items(this).unwrap_or_default() {
        let mut in_all = true;
        for other in &others {
            match set_contains(instance, *other, item) {
                Ok(Some(_)) => {}
                Ok(None) => {
                    in_all = false;
                    break;
                }
                Err(error) => {
                    for kept_item in kept {
                        instance.release(kept_item);
                    }
                    for other in others {
                        instance.release(other);
                    }
                    return Err(error);
                }
            }
        }
        if in_all {
            instance.retain(item);
            kept.push(item);
        }
    }
    for other in others {
        instance.release(other);
    }
    Ok(set_result_with_type(instance, this, kept))
}

/// `set.difference(other, …)`：结果类型与顺序跟随接收者。
pub(crate) fn set_difference_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.difference() takes no keyword arguments",
        ));
    }
    let (this, rest) = set_method_receiver(instance, bound, args, "difference")?;
    let mut others: Vec<NonNull<Header>> = Vec::new();
    for argument in &rest {
        match collect_other_set(instance, *argument, false) {
            Ok(other) => others.push(other),
            Err(error) => {
                for other in others {
                    instance.release(other);
                }
                return Err(error);
            }
        }
    }
    let mut kept: Vec<NonNull<Header>> = Vec::new();
    for item in instance.set_items(this).unwrap_or_default() {
        let mut in_any = false;
        for other in &others {
            match set_contains(instance, *other, item) {
                Ok(Some(_)) => {
                    in_any = true;
                    break;
                }
                Ok(None) => {}
                Err(error) => {
                    for kept_item in kept {
                        instance.release(kept_item);
                    }
                    for other in others {
                        instance.release(other);
                    }
                    return Err(error);
                }
            }
        }
        if !in_any {
            instance.retain(item);
            kept.push(item);
        }
    }
    for other in others {
        instance.release(other);
    }
    Ok(set_result_with_type(instance, this, kept))
}

/// `set.symmetric_difference(other)`：结果类型跟随接收者；other 按 set 语义去重。
pub(crate) fn set_symmetric_difference_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.symmetric_difference() takes no keyword arguments",
        ));
    }
    let (this, rest) = set_method_receiver(instance, bound, args, "symmetric_difference")?;
    if rest.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "symmetric_difference() takes exactly one argument ({} given)",
                rest.len()
            ),
        ));
    }
    let other = collect_other_set(instance, rest[0], false)?;
    let mut result: Vec<NonNull<Header>> = Vec::new();
    for item in instance.set_items(this).unwrap_or_default() {
        match set_contains(instance, other, item) {
            Ok(Some(_)) => {}
            Ok(None) => {
                instance.retain(item);
                result.push(item);
            }
            Err(error) => {
                for result_item in result {
                    instance.release(result_item);
                }
                instance.release(other);
                return Err(error);
            }
        }
    }
    for item in instance.set_items(other).unwrap_or_default() {
        match set_contains(instance, this, item) {
            Ok(Some(_)) => {}
            Ok(None) => {
                instance.retain(item);
                result.push(item);
            }
            Err(error) => {
                for result_item in result {
                    instance.release(result_item);
                }
                instance.release(other);
                return Err(error);
            }
        }
    }
    instance.release(other);
    Ok(set_result_with_type(instance, this, result))
}

/// `set.difference_update(*others)`。
pub(crate) fn set_difference_update_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.difference_update() takes no keyword arguments",
        ));
    }
    let (this, rest) = set_method_receiver(instance, bound, args, "difference_update")?;
    for argument in rest {
        let other = collect_other_set(instance, argument, false)?;
        for item in instance.set_items(other).unwrap_or_default() {
            if let Err(error) = remove_if_present(instance, this, item) {
                instance.release(other);
                return Err(error);
            }
        }
        instance.release(other);
    }
    Ok(instance.retain(instance.singletons().none()))
}

/// `set.intersection_update(*others)`。
pub(crate) fn set_intersection_update_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.intersection_update() takes no keyword arguments",
        ));
    }
    let (this, rest) = set_method_receiver(instance, bound, args, "intersection_update")?;
    let mut others: Vec<NonNull<Header>> = Vec::new();
    for argument in &rest {
        match collect_other_set(instance, *argument, true) {
            Ok(other) => others.push(other),
            Err(error) => {
                for other in others {
                    instance.release(other);
                }
                return Err(error);
            }
        }
    }
    for item in instance.set_items(this).unwrap_or_default() {
        let mut keep = true;
        for other in &others {
            match set_contains(instance, *other, item) {
                Ok(Some(_)) => {}
                Ok(None) => {
                    keep = false;
                    break;
                }
                Err(error) => {
                    for other in others {
                        instance.release(other);
                    }
                    return Err(error);
                }
            }
        }
        if !keep {
            if let Err(error) = remove_if_present(instance, this, item) {
                for other in others {
                    instance.release(other);
                }
                return Err(error);
            }
        }
    }
    for other in others {
        instance.release(other);
    }
    Ok(instance.retain(instance.singletons().none()))
}

/// `set.symmetric_difference_update(other)`。
pub(crate) fn set_symmetric_difference_update_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "set.symmetric_difference_update() takes no keyword arguments",
        ));
    }
    let (this, rest) = set_method_receiver(instance, bound, args, "symmetric_difference_update")?;
    if rest.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "symmetric_difference_update() takes exactly one argument ({} given)",
                rest.len()
            ),
        ));
    }
    let other = collect_other_set(instance, rest[0], false)?;
    for item in instance.set_items(other).unwrap_or_default() {
        match set_contains(instance, this, item) {
            Ok(Some(_)) => {
                if let Err(error) = remove_if_present(instance, this, item) {
                    instance.release(other);
                    return Err(error);
                }
            }
            Ok(None) => {
                let owned = instance.retain(item);
                if let Err(error) = set_insert(instance, this, owned) {
                    instance.release(other);
                    return Err(error);
                }
            }
            Err(error) => {
                instance.release(other);
                return Err(error);
            }
        }
    }
    instance.release(other);
    Ok(instance.retain(instance.singletons().none()))
}

/// `set.issubset(other)`（round 92）：接收者的每个元素都在实参里 ✓（实参必须是单个可迭代 ✓）。
pub(crate) fn set_issubset_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let (this, rest) = set_method_receiver(instance, bound, args, "issubset")?;
    let Some(argument) = rest.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "issubset() takes exactly one argument (0 given)",
        ));
    };
    let other = collect_iterable_owned(instance, argument)?;
    let mut missing = false;
    for item in instance.set_items(this).unwrap_or_default() {
        let mut present = false;
        for existing in &other {
            if crate::executor::values::values_equal_public(instance, *existing, item)? {
                present = true;
                break;
            }
        }
        if !present {
            missing = true;
            break;
        }
    }
    for item in other {
        instance.release(item);
    }
    Ok(instance.new_bool(!missing))
}

/// `set.isdisjoint(other)`（round 92）：接收者与实参没有公共元素 ✓。
pub(crate) fn set_isdisjoint_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let (this, rest) = set_method_receiver(instance, bound, args, "isdisjoint")?;
    let Some(argument) = rest.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "isdisjoint() takes exactly one argument (0 given)",
        ));
    };
    let other = collect_iterable_owned(instance, argument)?;
    let mut shared = false;
    for item in instance.set_items(this).unwrap_or_default() {
        for existing in &other {
            if crate::executor::values::values_equal_public(instance, *existing, item)? {
                shared = true;
                break;
            }
        }
        if shared {
            break;
        }
    }
    for item in other {
        instance.release(item);
    }
    Ok(instance.new_bool(!shared))
}
