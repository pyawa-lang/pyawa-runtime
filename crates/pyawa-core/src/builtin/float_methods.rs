// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `float` 的类型方法面：`__floor__`/`__ceil__`/`__trunc__`/`__truediv__`。

use crate::HotId;
use crate::builtin_objects::FloatObject;
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

pub(crate) fn float_payload(instance: &Instance, object: NonNull<Header>) -> Option<f64> {
    if let Some(value) = instance.float_value(object) {
        return Some(value);
    }
    let float_type = instance.hot_type(HotId::Float)?;
    if instance.is_subtype(instance.type_of(object), float_type) {
        // SAFETY: float 子类与 float 同布局。
        return Some(unsafe { &*object.as_ptr().cast::<FloatObject>() }.value);
    }
    None
}

/// `__float__` 返回值 → double：精确 float 直接取；float 子类按弃用口径取载荷；
/// 其余类型报参照的 `__float__ returned non-float`。
pub(crate) fn float_result_value(
    instance: &Instance,
    result: NonNull<Header>,
) -> Result<f64, crate::ExecError> {
    if let Some(value) = instance.float_value(result) {
        return Ok(value);
    }
    if let Some(value) = float_payload(instance, result) {
        crate::executor::runtime::warn_deprecation(
            instance,
            "Floating point number returned by __float__, use float.__float__ instead",
        );
        return Ok(value);
    }
    let kind = instance.type_name(instance.type_of(result));
    Err(instance.raise_builtin_error(
        "TypeError",
        &format!("__float__ returned non-float (type {kind})"),
    ))
}

/// `float.__float__`：返回同值的精确 float（float 子类的默认实现也落到这里）。
pub(crate) fn float_float_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "float.__float__() takes no keyword arguments",
        ));
    }
    let (receiver, rest) = match (bound, args.split_first()) {
        (Some(receiver), _) => (receiver, args),
        (None, Some((first, rest))) => (*first, rest),
        (None, None) => {
            return Err(instance.raise_builtin_error(
                "TypeError",
                "descriptor '__float__' of 'float' object needs an argument",
            ))
        }
    };
    if !rest.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("expected 0 arguments, got {}", rest.len()),
        ));
    }
    let Some(value) = float_payload(instance, receiver) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__float__' requires a 'float' object",
        ));
    };
    Ok(instance.new_float(value))
}

/// `float.__hash__`：有限值走数值哈希；NaN 按对象身份哈希（与 `object.__hash__` 一致）。
pub(crate) fn float_hash_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "float.__hash__() takes no keyword arguments",
        ));
    }
    let (receiver, rest) = match (bound, args.split_first()) {
        (Some(receiver), _) => (receiver, args),
        (None, Some((first, rest))) => (*first, rest),
        (None, None) => {
            return Err(instance.raise_builtin_error(
                "TypeError",
                "descriptor '__hash__' of 'float' object needs an argument",
            ))
        }
    };
    if !rest.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("expected 0 arguments, got {}", rest.len()),
        ));
    }
    let Some(value) = float_payload(instance, receiver) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__hash__' requires a 'float' object",
        ));
    };
    let hash = if value.is_nan() {
        crate::builtin::object::hash_object_identity(receiver)
    } else {
        crate::executor::hash_double_value(value)
    };
    Ok(instance.new_int(hash))
}

#[derive(Clone, Copy)]
enum FloatRoundKind {
    Floor,
    Ceil,
    Trunc,
}

fn float_round_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
    name: &str,
    kind: FloatRoundKind,
) -> Result<NonNull<Header>, crate::ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("float.{name}() takes no keyword arguments"),
        ));
    }
    if !args.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("float.{name}() takes no arguments ({} given)", args.len()),
        ));
    }
    let Some(owner) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("descriptor '{name}' of 'float' object needs an argument"),
        ));
    };
    let Some(value) = float_payload(instance, owner) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "descriptor '{name}' requires a 'float' object but received a '{}'",
                instance.type_name(instance.type_of(owner))
            ),
        ));
    };
    if value.is_nan() {
        return Err(instance.raise_builtin_error("ValueError", "cannot convert float NaN to integer"));
    }
    if value.is_infinite() {
        return Err(instance.raise_builtin_error(
            "OverflowError",
            "cannot convert float infinity to integer",
        ));
    }
    let mut truncated = crate::bigint::BigInt::from_f64_truncated(value);
    match kind {
        FloatRoundKind::Floor if value < 0.0 && value.fract() != 0.0 => {
            truncated = truncated.sub(&crate::bigint::BigInt::from_i64(1));
        }
        FloatRoundKind::Ceil if value > 0.0 && value.fract() != 0.0 => {
            truncated = truncated.add(&crate::bigint::BigInt::from_i64(1));
        }
        _ => {}
    }
    Ok(instance.new_int_value(crate::bigint::IntValue::from_big(truncated)))
}

pub(crate) fn float_floor_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    float_round_native(instance, bound, args, kwargs, "__floor__", FloatRoundKind::Floor)
}

pub(crate) fn float_ceil_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    float_round_native(instance, bound, args, kwargs, "__ceil__", FloatRoundKind::Ceil)
}

pub(crate) fn float_trunc_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    float_round_native(instance, bound, args, kwargs, "__trunc__", FloatRoundKind::Trunc)
}

fn float_round_descriptor(
    instance: &Instance,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
    name: &str,
    handler: fn(&Instance, Option<NonNull<Header>>, &[NonNull<Header>], &[(NonNull<Header>, NonNull<Header>)]) -> Result<NonNull<Header>, crate::ExecError>,
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = args.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("descriptor '{name}' of 'float' object needs an argument"),
        ));
    };
    handler(instance, Some(owner), &args[1..], kwargs)
}

pub(crate) fn float_floor_descriptor(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    float_round_descriptor(instance, args, kwargs, "__floor__", float_floor_native)
}

pub(crate) fn float_ceil_descriptor(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    float_round_descriptor(instance, args, kwargs, "__ceil__", float_ceil_native)
}

pub(crate) fn float_trunc_descriptor(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    float_round_descriptor(instance, args, kwargs, "__trunc__", float_trunc_native)
}

pub(crate) fn float_truediv_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "float.__truediv__() takes no keyword arguments",
        ));
    }
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("expected 1 argument, got {}", args.len()),
        ));
    }
    let Some(owner) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__truediv__' of 'float' object needs an argument",
        ));
    };
    if float_payload(instance, owner).is_none() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "descriptor '__truediv__' requires a 'float' object but received a '{}'",
                instance.type_name(instance.type_of(owner))
            ),
        ));
    }
    crate::executor::arithmetic::arithmetic_public(instance, owner, args[0], "/", 0)
}

pub(crate) fn float_truediv_descriptor(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = args.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__truediv__' of 'float' object needs an argument",
        ));
    };
    float_truediv_native(instance, Some(owner), &args[1..], kwargs)
}

