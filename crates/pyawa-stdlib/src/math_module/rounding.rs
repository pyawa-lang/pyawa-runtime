// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math.floor` / `math.ceil` / `math.trunc`：特殊方法协议 ＋ 数值回退。

use super::*;

fn one_argument<'a>(
    instance: &Instance,
    args: &'a [NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
    name: &str,
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("math.{name}() takes no keyword arguments"),
        ));
    }
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("math.{name}() takes exactly one argument ({} given)", args.len()),
        ));
    }
    Ok(args[0])
}

/// 特殊方法只看**类型 MRO**（不走实例字典），并让描述符错误原样透出。
fn call_special_method(
    instance: &Instance,
    value: NonNull<Header>,
    name: &str,
) -> Result<Option<NonNull<Header>>, ExecError> {
    let ty = instance.type_of(value);
    let Some(found) = pyawa_core::executor::attribute::attribute_optional(
        instance,
        ty.cast::<Header>(),
        name,
    )? else {
        return Ok(None);
    };
    let outcome = pyawa_core::executor::call::call_value(instance, found, &[value], &[]);
    instance.release(found);
    Ok(Some(outcome?))
}

fn rounded_float_to_int(
    instance: &Instance,
    value: f64,
    operation: fn(f64) -> f64,
) -> Result<NonNull<Header>, ExecError> {
    let rounded = operation(value);
    if !(rounded >= i64::MIN as f64 && rounded <= i64::MAX as f64) {
        return Err(instance.raise_builtin_error("OverflowError", "int too large to convert"));
    }
    Ok(instance.new_int(rounded as i64))
}

fn floor_ceil(
    instance: &Instance,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
    name: &str,
    dunder: &str,
    operation: fn(f64) -> f64,
) -> Result<NonNull<Header>, ExecError> {
    let value = one_argument(instance, args, kwargs, name)?;
    if let Some(result) = call_special_method(instance, value, dunder)? {
        return Ok(result);
    }
    if let Some(integer) = instance.int_of(value) {
        return Ok(instance.new_int_value(integer));
    }
    let number = real_argument(instance, value)?;
    rounded_float_to_int(instance, number, operation)
}

pub(crate) fn floor_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    floor_ceil(instance, args, kwargs, "floor", "__floor__", f64::floor)
}

pub(crate) fn ceil_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    floor_ceil(instance, args, kwargs, "ceil", "__ceil__", f64::ceil)
}

pub(crate) fn trunc_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = one_argument(instance, args, kwargs, "trunc")?;
    if let Some(result) = call_special_method(instance, value, "__trunc__")? {
        return Ok(result);
    }
    if let Some(integer) = instance.int_of(value) {
        return Ok(instance.new_int_value(integer));
    }
    if let Some(number) = instance.float_value(value) {
        return rounded_float_to_int(instance, number, f64::trunc);
    }
    let name = instance.type_name(instance.type_of(value));
    Err(instance.raise_builtin_error(
        "TypeError",
        &format!("type {name} doesn't define __trunc__ method"),
    ))
}
