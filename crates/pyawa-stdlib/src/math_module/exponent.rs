// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math` 的二进制指数运算：`ldexp`、`frexp`、`exp2`、`ulp`（纯 Rust，不新增依赖）。

use super::*;
use pyawa_core::bigint::IntValue;

fn exactly_two(instance: &Instance, name: &str, count: usize) -> Result<(), ExecError> {
    if count == 2 {
        Ok(())
    } else {
        Err(instance.raise_builtin_error(
            "TypeError",
            &format!("{name}() takes exactly 2 arguments ({count} given)"),
        ))
    }
}

/// `2**exponent` 的精确正规数（`-1022..=1023`）。
fn power_of_two(exponent: i32) -> f64 {
    debug_assert!((-1022..=1023).contains(&exponent));
    f64::from_bits(((exponent + 1023) as u64) << 52)
}

/// 拆出 `frexp` 的 `(m, e)`；有限非零值满足 `x == m * 2**e`、`0.5 <= |m| < 1`。
fn frexp_parts(value: f64) -> (f64, i32) {
    if value == 0.0 || !value.is_finite() {
        return (value, 0);
    }
    let bits = value.to_bits();
    let sign = bits & (1u64 << 63);
    let mut exponent_field = ((bits >> 52) & 0x7ff) as i32;
    let mut fraction = bits & 0x000f_ffff_ffff_ffff;
    let mut shift = 0i32;
    if exponent_field == 0 {
        // 次正规：乘 2**64 归一（精确），随后减去这 64。
        let scaled = (value * power_of_two(64)).to_bits();
        exponent_field = ((scaled >> 52) & 0x7ff) as i32;
        fraction = scaled & 0x000f_ffff_ffff_ffff;
        shift = -64;
    }
    let mantissa = f64::from_bits(sign | (1022u64 << 52) | fraction);
    (mantissa, exponent_field - 1023 + 1 + shift)
}

/// `math.ldexp(x, i)`：`x * 2**i`；指数接受任意精度整数。
///
/// 超出 `i32` 的指数按数学结果处理：正指数 ⇒ 有限非零值 `OverflowError`，负指数 ⇒ 带符号零；
/// `0`／`inf`／`nan` 不随指数改变。
pub(crate) fn ldexp_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    exactly_two(instance, "ldexp", args.len())?;
    let value = real_argument(instance, args[0])?;
    let Some(exponent) = instance.int_of(args[1]) else {
        let name = instance.type_name(instance.type_of(args[1]));
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("ldexp() argument 2 must be int, not {name}"),
        ));
    };
    if value == 0.0 || value.is_infinite() || value.is_nan() {
        return Ok(instance.new_float(value));
    }
    if exponent.cmp(&IntValue::from_i64(i64::from(i32::MAX)))
        == core::cmp::Ordering::Greater
    {
        return Err(instance.raise_builtin_error("OverflowError", "math range error"));
    }
    if exponent.cmp(&IntValue::from_i64(i64::from(i32::MIN)))
        == core::cmp::Ordering::Less
    {
        let zero = if value.is_sign_negative() { -0.0 } else { 0.0 };
        return Ok(instance.new_float(zero));
    }
    let exponent = exponent.to_i64().expect("已在 i32 范围内");
    let (_, value_exponent) = frexp_parts(value);
    let target = i64::from(value_exponent) + exponent;
    if target > 1024 {
        return Err(instance.raise_builtin_error("OverflowError", "math range error"));
    }
    if target < -1074 {
        let zero = if value.is_sign_negative() { -0.0 } else { 0.0 };
        return Ok(instance.new_float(zero));
    }
    let mut remaining = exponent;
    let mut result = value;
    while remaining > 1023 {
        result *= power_of_two(1023);
        remaining -= 1023;
    }
    while remaining < -1022 {
        result *= power_of_two(-1022);
        remaining += 1022;
    }
    if remaining != 0 {
        result *= power_of_two(remaining as i32);
    }
    if result.is_infinite() {
        return Err(instance.raise_builtin_error("OverflowError", "math range error"));
    }
    Ok(instance.new_float(result))
}

/// `math.frexp(x)`：返回 `(m, e)`，`m` 在 `[0.5, 1)`，`x == m * 2**e`。
pub(crate) fn frexp_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = float_argument(instance, args, "frexp")?;
    let (mantissa, exponent) = frexp_parts(value);
    let mantissa = instance.new_float(mantissa);
    let exponent = instance.new_int(i64::from(exponent));
    Ok(instance.new_tuple(vec![mantissa, exponent]))
}

/// `math.exp2(x)`：2 的 `x` 次方；溢出抛 `OverflowError`。
pub(crate) fn exp2_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = float_argument(instance, args, "exp2")?;
    let result = 2.0f64.powf(value);
    if result.is_infinite() && value.is_finite() {
        return Err(instance.raise_builtin_error("OverflowError", "math range error"));
    }
    Ok(instance.new_float(result))
}

/// `math.ulp(x)`：`x` 处相邻两个浮点的间距；零给最小次正规数，`inf`／`nan` 原样。
pub(crate) fn ulp_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = float_argument(instance, args, "ulp")?;
    let result = if value.is_nan() {
        f64::NAN
    } else if value.is_infinite() {
        f64::INFINITY
    } else if value == 0.0 {
        f64::from_bits(1)
    } else {
        let exponent = ((value.abs().to_bits() >> 52) & 0x7ff) as i32;
        if exponent == 0 {
            f64::from_bits(1)
        } else if exponent <= 52 {
            f64::from_bits(1u64 << (exponent - 1))
        } else {
            f64::from_bits(((exponent - 52) as u64) << 52)
        }
    };
    Ok(instance.new_float(result))
}
