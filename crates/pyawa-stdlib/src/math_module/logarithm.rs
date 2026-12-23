// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math` 的对数函数：大整数按位宽计算（不先转 float），并保留参照的域错误文案。

use super::*;
use pyawa_core::bigint::BigInt;

fn natural_log_big(value: &BigInt) -> f64 {
    let bits = value.bit_length();
    if bits <= 53 {
        return value.to_f64().ln();
    }
    let shift = bits - 53;
    let top = value.shr(shift).to_f64();
    top.ln() + shift as f64 * core::f64::consts::LN_2
}

fn log2_big(value: &BigInt) -> f64 {
    let bits = value.bit_length();
    if bits <= 53 {
        return value.to_f64().log2();
    }
    let shift = bits - 53;
    let top = value.shr(shift).to_f64();
    top.log2() + shift as f64
}

fn natural_log_argument(
    instance: &Instance,
    value: NonNull<Header>,
) -> Result<f64, ExecError> {
    if let Some(integer) = instance.int_of(value) {
        let big = integer.to_bigint();
        if big.signum() <= 0 {
            return Err(instance.raise_builtin_error("ValueError", "expected a positive input"));
        }
        let number = big.to_f64();
        if number.is_finite() {
            return Ok(number.ln());
        }
        return Ok(natural_log_big(&big));
    }
    let number = real_argument(instance, value)?;
    if number <= 0.0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected a positive input, got {number:?}"),
        ));
    }
    Ok(number.ln())
}

pub(crate) fn log_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.is_empty() || args.len() > 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("log() takes 1 or 2 arguments ({} given)", args.len()),
        ));
    }
    let value = natural_log_argument(instance, args[0])?;
    match args.get(1) {
        None => Ok(instance.new_float(value)),
        Some(base) => {
            let base = natural_log_argument(instance, *base)?;
            if base == 0.0 {
                return Err(instance.raise_builtin_error(
                    "ZeroDivisionError",
                    "division by zero",
                ));
            }
            Ok(instance.new_float(value / base))
        }
    }
}

pub(crate) fn log2_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("log2() takes exactly one argument ({} given)", args.len()),
        ));
    }
    if let Some(integer) = instance.int_of(args[0]) {
        let big = integer.to_bigint();
        if big.signum() <= 0 {
            return Err(instance.raise_builtin_error("ValueError", "expected a positive input"));
        }
        let number = big.to_f64();
        let result = if number.is_finite() { number.log2() } else { log2_big(&big) };
        return Ok(instance.new_float(result));
    }
    let value = real_argument(instance, args[0])?;
    if value <= 0.0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected a positive input, got {value:?}"),
        ));
    }
    Ok(instance.new_float(value.log2()))
}

pub(crate) fn log10_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("log10() takes exactly one argument ({} given)", args.len()),
        ));
    }
    if let Some(integer) = instance.int_of(args[0]) {
        let big = integer.to_bigint();
        if big.signum() <= 0 {
            return Err(instance.raise_builtin_error("ValueError", "expected a positive input"));
        }
        let number = big.to_f64();
        let result = if number.is_finite() {
            number.log10()
        } else {
            natural_log_big(&big) / core::f64::consts::LN_10
        };
        return Ok(instance.new_float(result));
    }
    let value = real_argument(instance, args[0])?;
    if value <= 0.0 {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected a positive input, got {value:?}"),
        ));
    }
    Ok(instance.new_float(value.log10()))
}
