// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 任意精度整数的真除法（两侧任一超出 f64 时的缩放路径）。

use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

/// 把有限 `value` 缩放到 `2**(-scale)`（scale ≥ 0）。
fn scale_down_by_pow2(mut value: f64, mut scale: i64) -> f64 {
    while scale > 1022 {
        value *= f64::from_bits(((1023 - 1022) as u64) << 52);
        scale -= 1022;
        if value == 0.0 {
            return value;
        }
    }
    if scale > 0 {
        value *= f64::from_bits(((1023 - scale) as u64) << 52);
    }
    value
}

/// 任意精度整数的真除法（两个操作数任一超出 f64 时走这里）。
pub(crate) fn divide_big_ints(
    instance: &Instance,
    left: &crate::bigint::BigInt,
    right: &crate::bigint::BigInt,
) -> Result<NonNull<Header>, crate::executor::ExecError> {
    if right.is_zero() {
        return Err(instance.raise_builtin_error("ZeroDivisionError", "division by zero"));
    }
    let negative = (left.signum() < 0) != (right.signum() < 0);
    let a = left.abs();
    let b = right.abs();
    let difference = a.bit_length() as i64 - b.bit_length() as i64;
    if difference < -1075 {
        let zero = if negative { -0.0 } else { 0.0 };
        return Ok(instance.new_float(zero));
    }
    if difference > 1024 {
        return Err(instance.raise_builtin_error(
            "OverflowError",
            "integer division result too large for a float",
        ));
    }
    let (quotient, scale) = if difference <= 60 {
        let shift = 60 - difference;
        let scaled = a.shl(shift as u64).unwrap_or_else(|| a.clone());
        let (quotient, _) = scaled
            .divmod_floor(&b)
            .unwrap_or((crate::bigint::BigInt::zero(), crate::bigint::BigInt::zero()));
        (quotient, shift)
    } else {
        let (quotient, _) = a
            .divmod_floor(&b)
            .unwrap_or((crate::bigint::BigInt::zero(), crate::bigint::BigInt::zero()));
        (quotient, 0)
    };
    let value = scale_down_by_pow2(quotient.to_f64(), scale);
    if value.is_infinite() {
        return Err(instance.raise_builtin_error(
            "OverflowError",
            "integer division result too large for a float",
        ));
    }
    Ok(instance.new_float(if negative { -value } else { value }))
}
