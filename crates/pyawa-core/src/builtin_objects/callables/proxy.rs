// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `_weakref.proxy` 的真实代理对象：弱持目标，转发 str/repr/属性/调用。

use super::*;

/// 代理的目标读取：`None`＝不是代理；`Some(None)`＝目标已死；`Some(Some(t))`＝活着。
pub fn proxy_target(
    instance: &Instance,
    object: NonNull<Header>,
) -> Option<Option<NonNull<Header>>> {
    let proxy_type = instance.type_named("ProxyType")?;
    if instance.type_of(object) != proxy_type {
        return None;
    }
    // SAFETY: ProxyType 复用 WeakRefObject 布局。
    Some(unsafe { &*object.as_ptr().cast::<WeakRefObject>() }.target())
}

/// `_weakref.proxy(obj, callback=None)`：无回调时按参照复用同一目标的现有代理。
pub fn proxy_create(
    instance: &Instance,
    args: &[NonNull<Header>],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(target) = args.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "proxy expected at least 1 argument, got 0",
        ));
    };
    if !instance.is_weakrefable(target) {
        let name = instance.type_name(instance.type_of(target)).to_owned();
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("cannot create weak reference to '{name}' object"),
        ));
    }
    let Some(proxy_type) = instance.type_named("ProxyType") else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "ProxyType is not available",
        ));
    };
    let callback = args
        .get(1)
        .copied()
        .filter(|value| *value != instance.singletons().none());
    if callback.is_none() {
        for weak in instance.weakrefs_of(target) {
            if instance.type_of(weak) == proxy_type {
                // SAFETY: 类型身份已确认（WeakRefObject 布局）。
                let object = unsafe { &*weak.as_ptr().cast::<WeakRefObject>() };
                if object.callback().is_none() {
                    return Ok(instance.retain(weak));
                }
            }
        }
    }
    // SAFETY: 目标已确认可弱引用；代理沿用 WeakRefObject 布局。
    unsafe { weakref_new(proxy_type, args, instance) }
}

pub unsafe fn proxy_getattr(
    ptr: *mut Header,
    name: &str,
    instance: &Instance,
) -> Option<NonNull<Header>> {
    // `__setattr__`/`__delattr__` 由 ProxyType 自己的转发方法处理（协议会用代理自身当 self）。
    if name == "__setattr__" || name == "__delattr__" || name == "__hash__" {
        return None;
    }
    // SAFETY: ptr 是存活 proxy。
    let object = unsafe { &*ptr.cast::<WeakRefObject>() };
    let target = object.target()?;
    instance.attribute_optional_discarding(target, name)
}

pub unsafe fn proxy_str(ptr: *mut Header, instance: &Instance) -> Result<String, crate::ExecError> {
    // SAFETY: ptr 是存活 proxy。
    let object = unsafe { &*ptr.cast::<WeakRefObject>() };
    let Some(target) = object.target() else {
        return Err(instance.raise_builtin_error(
            "ReferenceError",
            "weakly-referenced object no longer exists",
        ));
    };
    let Some(value) =
        crate::executor::call::call_object_method(instance, target, "__str__", &[])?
    else {
        return Err(instance.raise_builtin_error("TypeError", "proxy target has no __str__"));
    };
    let text = instance.text_of(value).map(|text| text.to_owned());
    instance.release(value);
    text.ok_or_else(|| instance.raise_builtin_error("TypeError", "__str__ returned non-string"))
}

pub unsafe fn proxy_repr(ptr: *mut Header, instance: &Instance) -> Result<String, crate::ExecError> {
    // SAFETY: ptr 是存活 proxy。
    let object = unsafe { &*ptr.cast::<WeakRefObject>() };
    match object.target() {
        Some(target) => {
            let target_type = instance.type_name(instance.type_of(target));
            Ok(format!(
                "<weakproxy at 0x{:x}; to '{}' at 0x{:x}>",
                ptr as usize,
                target_type,
                target.as_ptr() as usize
            ))
        }
        None => Ok(format!("<weakproxy at 0x{:x}; dead>", ptr as usize)),
    }
}

pub unsafe fn proxy_call(
    ptr: *mut Header,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
    instance: &Instance,
) -> Result<NonNull<Header>, crate::ExecError> {
    // SAFETY: ptr 是存活 proxy。
    let object = unsafe { &*ptr.cast::<WeakRefObject>() };
    let Some(target) = object.target() else {
        return Err(instance.raise_builtin_error(
            "ReferenceError",
            "weakly-referenced object no longer exists",
        ));
    };
    crate::executor::call::call_value(instance, target, args, kwargs)
}

pub unsafe fn proxy_setattr(
    ptr: *mut Header,
    name: &str,
    value: Option<NonNull<Header>>,
    instance: &Instance,
) -> bool {
    // SAFETY: ptr 是存活 proxy。
    let object = unsafe { &*ptr.cast::<WeakRefObject>() };
    let Some(target) = object.target() else {
        return false;
    };
    let Some(value) = value else {
        return false;
    };
    match crate::executor::attribute::attribute_write(instance, target, name, value) {
        Ok(()) => true,
        Err(error) => {
            crate::executor::runtime::discard_error(instance, &error);
            false
        }
    }
}

fn dunder_receiver(
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
) -> Option<(NonNull<Header>, &[NonNull<Header>])> {
    match bound {
        Some(this) => Some((this, args)),
        None => args.split_first().map(|(first, rest)| (*first, rest)),
    }
}

pub fn proxy_dunder_setattr(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some((this, rest)) = dunder_receiver(bound, args) else {
        return Err(instance.raise_builtin_error("TypeError", "__setattr__ expected 3 arguments"));
    };
    if !kwargs.is_empty() || rest.len() != 2 {
        return Err(instance.raise_builtin_error("TypeError", "__setattr__ expected 3 arguments"));
    }
    let target = {
        // SAFETY: this 是存活代理。
        let object = unsafe { &*this.as_ptr().cast::<WeakRefObject>() };
        object.target()
    };
    let Some(target) = target else {
        return Err(instance.raise_builtin_error(
            "ReferenceError",
            "weakly-referenced object no longer exists",
        ));
    };
    let Some(result) =
        crate::executor::call::call_object_method(instance, target, "__setattr__", &[rest[0], rest[1]])?
    else {
        return Err(instance.raise_builtin_error("TypeError", "target has no __setattr__"));
    };
    Ok(result)
}

pub fn proxy_dunder_delattr(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some((this, rest)) = dunder_receiver(bound, args) else {
        return Err(instance.raise_builtin_error("TypeError", "__delattr__ expected 2 arguments"));
    };
    if !kwargs.is_empty() || rest.len() != 1 {
        return Err(instance.raise_builtin_error("TypeError", "__delattr__ expected 2 arguments"));
    }
    let target = {
        // SAFETY: this 是存活代理。
        let object = unsafe { &*this.as_ptr().cast::<WeakRefObject>() };
        object.target()
    };
    let Some(target) = target else {
        return Err(instance.raise_builtin_error(
            "ReferenceError",
            "weakly-referenced object no longer exists",
        ));
    };
    let Some(result) =
        crate::executor::call::call_object_method(instance, target, "__delattr__", &[rest[0]])?
    else {
        return Err(instance.raise_builtin_error("TypeError", "target has no __delattr__"));
    };
    Ok(result)
}

fn dunder_call(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
    method: &str,
) -> Result<(NonNull<Header>, Option<NonNull<Header>>), crate::ExecError> {
    let Some((this, rest)) = dunder_receiver(bound, args) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("{method}() needs a receiver"),
        ));
    };
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error("TypeError", "unexpected keyword argument"));
    }
    let target = {
        // SAFETY: this 是存活代理。
        let object = unsafe { &*this.as_ptr().cast::<WeakRefObject>() };
        object.target()
    };
    let Some(target) = target else {
        return Err(instance.raise_builtin_error(
            "ReferenceError",
            "weakly-referenced object no longer exists",
        ));
    };
    let result = crate::executor::call::call_object_method(instance, target, method, rest)?;
    Ok((this, result))
}

macro_rules! proxy_forward {
    ($name:ident, $method:literal) => {
        pub fn $name(
            instance: &Instance,
            bound: Option<NonNull<Header>>,
            args: &[NonNull<Header>],
            kwargs: &[(NonNull<Header>, NonNull<Header>)],
        ) -> Result<NonNull<Header>, crate::ExecError> {
            let (_, result) = dunder_call(instance, bound, args, kwargs, $method)?;
            match result {
                Some(result) => Ok(result),
                None => Err(instance.raise_builtin_error(
                    "TypeError",
                    concat!("proxy target has no ", $method),
                )),
            }
        }
    };
}
proxy_forward!(proxy_dunder_eq, "__eq__");
proxy_forward!(proxy_dunder_ne, "__ne__");
proxy_forward!(proxy_dunder_dir, "__dir__");
proxy_forward!(proxy_dunder_bytes, "__bytes__");
proxy_forward!(proxy_dunder_floordiv, "__floordiv__");
proxy_forward!(proxy_dunder_ifloordiv, "__ifloordiv__");
proxy_forward!(proxy_dunder_matmul, "__matmul__");
proxy_forward!(proxy_dunder_rmatmul, "__rmatmul__");
proxy_forward!(proxy_dunder_imatmul, "__imatmul__");

pub fn proxy_dunder_iter(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let (this, result) = dunder_call(instance, bound, args, kwargs, "__iter__")?;
    match result {
        Some(result) => Ok(result),
        // 目标不是可迭代对象时交回代理自身；随后 __next__ 按参照报非迭代器。
        None => Ok(instance.retain(this)),
    }
}

pub fn proxy_dunder_next(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let (_, result) = dunder_call(instance, bound, args, kwargs, "__next__")?;
    match result {
        Some(result) => Ok(result),
        None => Err(instance.raise_builtin_error(
            "TypeError",
            "Weakref proxy referenced a non-iterator",
        )),
    }
}
