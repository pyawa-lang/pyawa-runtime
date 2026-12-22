// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math` 余下的公开名：反双曲函数、erf/gamma、fma、remainder、dist、comb/perm。

use super::*;
use pyawa_core::bigint::{BigInt, IntValue};

fn one_float(
    instance: &Instance,
    args: &[NonNull<Header>],
    name: &str,
) -> Result<f64, ExecError> {
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("{name}() takes exactly one argument ({} given)", args.len()),
        ));
    }
    real_argument(instance, args[0])
}

pub(crate) fn acosh_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = one_float(instance, args, "acosh")?;
    if value < 1.0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected argument value not less than 1, got {value:?}"),
        ));
    }
    Ok(instance.new_float(value.acosh()))
}

pub(crate) fn asinh_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    Ok(instance.new_float(one_float(instance, args, "asinh")?.asinh()))
}

pub(crate) fn atanh_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = one_float(instance, args, "atanh")?;
    if value.abs() >= 1.0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected a number between -1 and 1, got {value:?}"),
        ));
    }
    if value == 0.0 || value.is_nan() {
        return Ok(instance.new_float(value));
    }
    let result = if value.abs() > 0.5 {
        // 近 ±1 时 Rust 的 `atanh` 失准；用 log1p 差分避免相消。
        0.5 * (value.ln_1p() - (-value).ln_1p())
    } else {
        value.atanh()
    };
    Ok(instance.new_float(result))
}

fn erf_approx(value: f64) -> f64 {
    if value.is_nan() {
        return value;
    }
    if value.is_infinite() {
        return if value.is_sign_negative() { -1.0 } else { 1.0 };
    }
    let magnitude = value.abs();
    let result = if magnitude < 2.0 {
        let squared = magnitude * magnitude;
        let mut term = magnitude;
        let mut sum = magnitude;
        for index in 1..=128 {
            term *= -squared / index as f64;
            let contribution = term / (2 * index + 1) as f64;
            sum += contribution;
            if contribution.abs() <= sum.abs() * 1e-18 {
                break;
            }
        }
        sum * 2.0 / core::f64::consts::PI.sqrt()
    } else {
        1.0 - erfc_approx(magnitude)
    };
    if value.is_sign_negative() { -result } else { result }
}

pub(crate) fn erf_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    Ok(instance.new_float(erf_approx(one_float(instance, args, "erf")?)))
}

pub(crate) fn gamma_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = one_float(instance, args, "gamma")?;
    if value.is_nan() {
        return Ok(instance.new_float(f64::NAN));
    }
    if value.is_infinite() {
        if value > 0.0 {
            return Ok(instance.new_float(f64::INFINITY));
        }
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected a noninteger or positive integer, got {value:?}"),
        ));
    }
    if value == 0.0 || (value < 0.0 && value.fract() == 0.0) {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected a noninteger or positive integer, got {value:?}"),
        ));
    }
    let result = if value > 0.0 {
        lanczos_log_gamma(value).exp()
    } else {
        let pi = core::f64::consts::PI;
        pi / ((pi * value).sin() * lanczos_log_gamma(1.0 - value).exp())
    };
    if result.is_infinite() {
        return Err(instance.raise_builtin_error("OverflowError", "math range error"));
    }
    Ok(instance.new_float(result))
}

pub(crate) fn fma_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.len() != 3 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("fma() takes exactly 3 arguments ({} given)", args.len()),
        ));
    }
    let a = real_argument(instance, args[0])?;
    let b = real_argument(instance, args[1])?;
    let c = real_argument(instance, args[2])?;
    if a.is_nan() || b.is_nan() || c.is_nan() {
        return Ok(instance.new_float(f64::NAN));
    }
    let result = a.mul_add(b, c);
    if result.is_nan() {
        return Err(instance.raise_builtin_error("ValueError", "invalid value(s) for fma"));
    }
    if result.is_infinite() && a.is_finite() && b.is_finite() && c.is_finite() {
        return Err(instance.raise_builtin_error("OverflowError", "math range error"));
    }
    Ok(instance.new_float(result))
}

pub(crate) fn remainder_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.len() != 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("remainder() takes exactly 2 arguments ({} given)", args.len()),
        ));
    }
    let x = real_argument(instance, args[0])?;
    let y = real_argument(instance, args[1])?;
    if x.is_nan() || y.is_nan() {
        return Ok(instance.new_float(f64::NAN));
    }
    if y == 0.0 || x.is_infinite() {
        return Err(instance.raise_builtin_error("ValueError", "math domain error"));
    }
    if y.is_infinite() {
        return Ok(instance.new_float(x));
    }
    // 用 `fmod` 求截断余数（标准库的 fmod 不会因商过大而中间溢出），再按
    // IEEE 754 的就近取偶规则修正；半值并列时看商 n0 的奇偶。
    let remainder = x % y;
    if remainder == 0.0 {
        return Ok(instance.new_float(0.0f64.copysign(x)));
    }
    let y_abs = y.abs();
    let twice = remainder.abs() * 2.0;
    let result = if twice < y_abs {
        remainder
    } else if twice > y_abs {
        remainder - remainder.signum() * y_abs
    } else {
        let quotient = (x / y).trunc();
        if (quotient % 2.0) == 0.0 {
            remainder
        } else {
            remainder - remainder.signum() * y_abs
        }
    };
    let result = if result == 0.0 { 0.0f64.copysign(x) } else { result };
    Ok(instance.new_float(result))
}

pub(crate) fn dist_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.len() != 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("dist() takes exactly 2 arguments ({} given)", args.len()),
        ));
    }
    let left = match instance.iter_object(args[0]) {
        Ok(iterator) => iterator,
        Err(error) => return Err(error),
    };
    let right = match instance.iter_object(args[1]) {
        Ok(iterator) => iterator,
        Err(error) => {
            instance.release(left);
            return Err(error);
        }
    };
    let mut differences = Vec::new();
    loop {
        let left_item = match instance.advance_iterator(left) {
            Ok(item) => item,
            Err(error) => {
                instance.release(right);
                instance.release(left);
                return Err(error);
            }
        };
        let right_item = match instance.advance_iterator(right) {
            Ok(item) => item,
            Err(error) => {
                if let Some(item) = left_item {
                    instance.release(item);
                }
                instance.release(right);
                instance.release(left);
                return Err(error);
            }
        };
        match (left_item, right_item) {
            (None, None) => break,
            (Some(item), None) | (None, Some(item)) => {
                instance.release(item);
                instance.release(right);
                instance.release(left);
                return Err(instance.raise_builtin_error(
                    "ValueError",
                    "both points must have the same number of dimensions",
                ));
            }
            (Some(left_value), Some(right_value)) => {
                let left_number = real_argument(instance, left_value);
                let right_number = real_argument(instance, right_value);
                instance.release(left_value);
                instance.release(right_value);
                let (left_number, right_number) = match (left_number, right_number) {
                    (Ok(a), Ok(b)) => (a, b),
                    (Err(error), _) | (_, Err(error)) => {
                        instance.release(right);
                        instance.release(left);
                        return Err(error);
                    }
                };
                differences.push(left_number - right_number);
            }
        }
    }
    instance.release(right);
    instance.release(left);
    Ok(instance.new_float(hypot_values(&mut differences)))
}

fn loop_count(instance: &Instance, count: &BigInt) -> Result<i64, ExecError> {
    const MAX: i64 = 1_000_000;
    match count.to_i64() {
        Some(value) if value >= 0 && value <= MAX => Ok(value),
        _ => Err(instance.raise_builtin_error("OverflowError", "math range error")),
    }
}

fn descending_product(start: &BigInt, count: i64) -> BigInt {
    let mut result = BigInt::from_i64(1);
    for offset in 0..count {
        result = result.mul(&start.sub(&BigInt::from_i64(offset)));
    }
    result
}

pub(crate) fn comb_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.len() != 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("comb expected 2 arguments, got {}", args.len()),
        ));
    }
    let n = big_int_argument(instance, args[0], "comb")?;
    let k = big_int_argument(instance, args[1], "comb")?;
    if n.signum() < 0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            "n must be a non-negative integer",
        ));
    }
    if k.signum() < 0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            "k must be a non-negative integer",
        ));
    }
    if k.cmp(&n) == core::cmp::Ordering::Greater {
        return Ok(instance.new_int(0));
    }
    let complement = n.sub(&k);
    let effective = if k.cmp(&complement) == core::cmp::Ordering::Greater {
        complement
    } else {
        k
    };
    let count = loop_count(instance, &effective)?;
    let numerator = descending_product(&n, count);
    let denominator = descending_product(&effective, count);
    let result = numerator
        .divmod_floor(&denominator)
        .map(|(quotient, _)| quotient)
        .unwrap_or_else(BigInt::zero);
    Ok(instance.new_int_value(IntValue::from_big(result)))
}

pub(crate) fn perm_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.is_empty() || args.len() > 2 {
        let message = if args.is_empty() {
            "perm expected at least 1 argument, got 0".to_owned()
        } else {
            format!("perm expected at most 2 arguments, got {}", args.len())
        };
        return Err(instance.raise_builtin_error("TypeError", &message));
    }
    let n = big_int_argument(instance, args[0], "perm")?;
    let k = if args.len() == 2 && args[1] != instance.singletons().none() {
        big_int_argument(instance, args[1], "perm")?
    } else {
        n.clone()
    };
    if n.signum() < 0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            "n must be a non-negative integer",
        ));
    }
    if k.signum() < 0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            "k must be a non-negative integer",
        ));
    }
    if k.cmp(&n) == core::cmp::Ordering::Greater {
        return Ok(instance.new_int(0));
    }
    let count = loop_count(instance, &k)?;
    Ok(instance.new_int_value(IntValue::from_big(descending_product(&n, count))))
}
