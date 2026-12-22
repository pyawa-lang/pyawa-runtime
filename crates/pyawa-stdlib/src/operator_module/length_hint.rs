// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

/// `operator.length_hint(obj, default=0)`：先 `len()`，再 `type(obj).__length_hint__`。
pub(crate) fn length_hint_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "_operator.length_hint() takes no keyword arguments",
        ));
    }
    if args.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "length_hint expected at least 1 argument, got 0",
        ));
    }
    if args.len() > 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("length_hint expected at most 2 arguments, got {}", args.len()),
        ));
    }
    let object = args[0];
    let supplied_default = args.get(1).copied();
    if let Some(default) = supplied_default {
        if instance.int_of(default).is_none() {
            let name = instance.type_name(instance.type_of(default));
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("'{name}' object cannot be interpreted as an integer"),
            ));
        }
    }
    let fallback = |instance: &Instance| -> Result<NonNull<Header>, ExecError> {
        Ok(match supplied_default {
            Some(value) => instance.retain(value),
            None => instance.new_int(0),
        })
    };
    match instance.length_with_protocol(object) {
        Ok(Some(length)) => return Ok(instance.new_int(length as i64)),
        Ok(None) => {}
        Err(ExecError::Raised { exception }) => {
            let type_error = instance.type_named("TypeError").expect("TypeError 已登记");
            if instance.is_subtype(instance.type_of(exception.get()), type_error) {
                exception.discard();
            } else {
                return Err(ExecError::Raised { exception });
            }
        }
        Err(error) => return Err(error),
    }
    let object_type = instance.type_of(object).cast::<Header>();
    let hint = match instance.attribute_optional_of(object_type, "__length_hint__") {
        Ok(found) => found,
        Err(ExecError::Raised { exception }) => {
            let attribute_error = instance.type_named("AttributeError").expect("AttributeError 已登记");
            if instance.is_subtype(instance.type_of(exception.get()), attribute_error) {
                exception.discard();
                None
            } else {
                return Err(ExecError::Raised { exception });
            }
        }
        Err(error) => return Err(error),
    };
    let Some(hint) = hint else {
        return fallback(instance);
    };
    let outcome = pyawa_core::executor::call::call_value(instance, hint, &[object], &[]);
    instance.release(hint);
    let value = match outcome {
        Ok(value) => value,
        Err(ExecError::Raised { exception }) => {
            let type_error = instance.type_named("TypeError").expect("TypeError 已登记");
            if instance.is_subtype(instance.type_of(exception.get()), type_error) {
                exception.discard();
                return fallback(instance);
            }
            return Err(ExecError::Raised { exception });
        }
        Err(error) => return Err(error),
    };
    if value == instance.not_implemented() {
        instance.release(value);
        return fallback(instance);
    }
    let Some(number) = instance.int_of(value) else {
        let name = instance.type_name(instance.type_of(value));
        instance.release(value);
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("__length_hint__ must be integer, not {name}"),
        ));
    };
    if number.to_bigint().signum() < 0 {
        instance.release(value);
        return Err(instance.raise_builtin_error(
            "ValueError",
            "__length_hint__() should return >= 0",
        ));
    }
    Ok(value)
}
