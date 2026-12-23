// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `enumerate` 构造器（round 51）：类型对象、子类构造与 `__new__` 的关键字接收。
//!
//! 从 `constructors.rs` 拆出（该文件已到 800 行上限）；惰性迭代器载荷仍是
//! `builtin_objects::ItStateObject`，类型对象由 `bootstrap/builtins.rs` 登记。
use super::*;

/// **`enumerate(iterable, start=0)`** 的原生函数形态（保留给 `builtins` 的旧注册口；
/// 类型化之后 `builtins.enumerate` 指向 `enumerate` 类型对象，构造走 `__new__`）。
pub fn enumerate_new(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let ty = instance
        .hot_type(HotId::Enumerate)
        .expect("enumerate 类型已登记");
    enumerate_build(instance, ty, args, kwargs)
}

/// `enumerate` 类型的 `NewFn` 槽兜底（类型化后正常构造优先走 `__new__` 关键字通道）。
pub unsafe fn enumerate_construct(
    class: NonNull<crate::TypeObject>,
    args: &[NonNull<Header>],
    instance: &Instance,
) -> Result<NonNull<Header>, crate::ExecError> {
    enumerate_build(instance, class, args, &[])
}

/// **`enumerate.__new__(cls, iterable, start=0)`**（round 51）：类型调用把 `cls` 放在第一个
/// 实参；这里剥掉它并把关键字原样交给共享构造器（子类构造也走同一路）。
pub fn enumerate_dunder_new_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(class) = args.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "enumerate.__new__() missing required argument 'cls'",
        ));
    };
    enumerate_build(
        instance,
        class.cast::<crate::TypeObject>(),
        &args[1..],
        kwargs,
    )
}

/// 共享的 `enumerate` 构造：校验实参／关键字、取内层迭代器、把 `index` 与内层装进
/// `ItStateObject`；`class` 决定实例类型（`enumerate` 或用户子类）。
fn enumerate_build(
    instance: &Instance,
    class: NonNull<crate::TypeObject>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let mut iterable = args.first().copied();
    let mut start_object = args.get(1).copied();
    if args.len() > 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "enumerate() takes at most 2 arguments ({} given)",
                args.len() + kwargs.len()
            ),
        ));
    }
    for (key, value) in kwargs {
        match instance.text_of(*key) {
            Some("iterable") => {
                if iterable.is_some() {
                    return Err(instance.raise_builtin_error(
                        "TypeError",
                        "enumerate() got multiple values for argument 'iterable'",
                    ));
                }
                iterable = Some(*value);
            }
            Some("start") => {
                if start_object.is_some() {
                    return Err(instance.raise_builtin_error(
                        "TypeError",
                        "enumerate() got multiple values for argument 'start'",
                    ));
                }
                start_object = Some(*value);
            }
            Some(other) => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("'{other}' is an invalid keyword argument for enumerate()"),
                ));
            }
            None => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "enumerate() keywords must be strings",
                ));
            }
        }
    }
    let Some(iterable) = iterable else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "enumerate() missing required argument 'iterable'",
        ));
    };
    let start = match start_object {
        Some(value) => instance.int_of(value).ok_or_else(|| {
            let type_name = instance.type_name(instance.type_of(value));
            instance.raise_builtin_error(
                "TypeError",
                &format!("'{type_name}' object cannot be interpreted as an integer"),
            )
        })?,
        None => crate::bigint::IntValue::from_i64(0),
    };
    // **惰性**：把内层迭代器与当前 Python int 下标存进 `ItStateObject`；`advance_iterator`
    // 的专用分支每步推进内层并交 `(下标, 值)`。
    let inner = instance.iter_object(iterable)?;
    let index = instance.new_int_value(start);
    let iterator = instance.alloc(crate::builtin_objects::ItStateObject::new(
        class,
        core::cell::Cell::new(crate::builtin_objects::ItStateKind::Enumerate {
            inner,
            index,
        }),
    ));
    Ok(iterator.into_raw().cast::<Header>())
}
