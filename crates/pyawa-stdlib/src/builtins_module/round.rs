// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `round(number[, ndigits])`：整数/浮点与任意精度 `ndigits` 的边界语义。

use super::*;

/// 整数的 `ndigits < 0` 舍入（半偶，任意精度）；`ndigits` 为 None 或非负时原值返回。
fn round_integer_native(
    instance: &Instance,
    integer: pyawa_core::bigint::IntValue,
    digits: Option<BigInt>,
) -> Result<NonNull<Header>, ExecError> {
    let value = integer.to_bigint();
    let Some(digits) = digits else {
        return Ok(instance.new_int_value(integer));
    };
    if digits.signum() >= 0 {
        return Ok(instance.new_int_value(integer));
    }
    let scale = digits.abs();
    let Some(scale) = scale.to_i64() else {
        return Ok(instance.new_int_value(pyawa_core::bigint::IntValue::Small(0)));
    };
    let digit_count = value.abs().to_decimal().len() as i64;
    if scale > digit_count {
        return Ok(instance.new_int_value(pyawa_core::bigint::IntValue::Small(0)));
    }
    let Some(exponent) = u32::try_from(scale).ok() else {
        return Ok(instance.new_int_value(pyawa_core::bigint::IntValue::Small(0)));
    };
    let unit = BigInt::from_u64(10).pow_u32(exponent);
    let (quotient, remainder) = value.divmod_floor(&unit).expect("unit 非零");
    let half = unit.shr(1);
    let rounded = match remainder.cmp(&half) {
        core::cmp::Ordering::Less => quotient,
        core::cmp::Ordering::Greater => quotient.add(&BigInt::from_u64(1)),
        core::cmp::Ordering::Equal => {
            if quotient.bit_and(&BigInt::from_u64(1)).is_zero() {
                quotient
            } else {
                quotient.add(&BigInt::from_u64(1))
            }
        }
    };
    Ok(instance.new_int_value(
        pyawa_core::bigint::IntValue::from_big(rounded.mul(&unit)),
    ))
}

pub(crate) fn round_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    need_args(instance, "round", args, 1)?;
    if args.len() > 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("round expected at most 2 arguments, got {}", args.len()),
        ));
    }
    let mut ndigits_value = args.get(1).copied();
    for (key, value) in kwargs {
        let name = instance.text_of(*key).unwrap_or("<unknown>");
        match name {
            "ndigits" => {
                if ndigits_value.is_some() {
                    return Err(instance.raise_builtin_error(
                        "TypeError",
                        "round() got multiple values for argument 'ndigits'",
                    ));
                }
                ndigits_value = Some(*value);
            }
            other => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("round() got an unexpected keyword argument '{other}'"),
                ))
            }
        }
    }
    let digits: Option<BigInt> = match ndigits_value {
        None => None,
        Some(value) if value == instance.singletons().none() => None,
        Some(value) => match instance.int_of(value) {
            Some(integer) => Some(integer.to_bigint()),
            None => {
                let what = instance.type_name(instance.type_of(value));
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("'{what}' object cannot be interpreted as an integer"),
                ));
            }
        },
    };
    if let Some(integer) = instance.int_of(args[0]) {
        return round_integer_native(instance, integer, digits);
    }
    let Some(number) = instance.float_value(args[0]) else {
        if let Some(method) = instance.attribute_optional_of(args[0], "__round__")? {
            let call_args: Vec<NonNull<Header>> = match ndigits_value {
                Some(value) if value != instance.singletons().none() => vec![value],
                _ => Vec::new(),
            };
            let outcome =
                pyawa_core::executor::call::call_value(instance, method, &call_args, &[]);
            instance.release(method);
            return outcome;
        }
        let what = instance.type_name(instance.type_of(args[0]));
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("type {what} doesn't define __round__ method"),
        ));
    };
    match digits {
        None => {
            if number.is_nan() {
                return Err(instance.raise_builtin_error(
                    "ValueError",
                    "cannot convert float NaN to integer",
                ));
            }
            if number.is_infinite() {
                return Err(instance.raise_builtin_error(
                    "OverflowError",
                    "cannot convert float infinity to integer",
                ));
            }
            let rounded = number.round_ties_even();
            let wide = BigInt::from_f64_truncated(rounded);
            Ok(instance.new_int_value(pyawa_core::bigint::IntValue::from_big(wide)))
        }
        Some(digits) => {
            if number.is_nan() || number.is_infinite() {
                return Ok(instance.new_float(number));
            }
            let Some(digits) = digits.to_i64() else {
                if digits.signum() < 0 {
                    let zero = if number.is_sign_negative() { -0.0 } else { 0.0 };
                    return Ok(instance.new_float(zero));
                }
                return Ok(instance.new_float(number));
            };
            if digits >= 0 {
                // 小数点后 ≥ 1074 位时任何 f64 的十进制展开都已精确；整数值也不再变化。
                if digits >= 1074 || number.fract() == 0.0 {
                    return Ok(instance.new_float(number));
                }
                let text = format!("{number:.precision$}", precision = digits as usize);
                let rounded = text.parse::<f64>().unwrap_or(number);
                Ok(instance.new_float(rounded))
            } else if digits <= -309 {
                let zero = if number.is_sign_negative() { -0.0 } else { 0.0 };
                Ok(instance.new_float(zero))
            } else {
                let scale = 10f64.powi((-digits) as i32);
                let rounded = (number / scale).round_ties_even() * scale;
                if rounded.is_infinite() && number.is_finite() {
                    return Err(instance.raise_builtin_error("OverflowError", "rounded value too large to represent"));
                }
                Ok(instance.new_float(rounded))
            }
        }
    }
}

