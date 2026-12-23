// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 任意精度整数的**正确舍入真除法**（round 55；所有 `int / int`，含小整数）。

use crate::bigint::BigInt;
use crate::executor::ExecError;
use crate::header::Header;
use crate::instance::Instance;
use core::cmp::Ordering;
use core::ptr::NonNull;

const DBL_MANT_DIG: i64 = 53;
const DBL_MIN_EXP: i64 = -1021;
const DBL_MAX_EXP: i64 = 1024;

fn overflow(instance: &Instance) -> ExecError {
    instance.raise_builtin_error(
        "OverflowError",
        "integer division result too large for a float",
    )
}

/// 把 `q * 2^exp`（`q <= 2^53`）按 IEEE 精确构造为 f64。
fn ldexp(q: u64, exp: i64) -> f64 {
    if q == 0 {
        return 0.0;
    }
    let mut q = q;
    let mut exp = exp;
    if q == (1u64 << 53) {
        q >>= 1;
        exp += 1;
    }
    let bits = 64 - q.leading_zeros() as i64;
    let shift = 53 - bits;
    let mantissa = q << shift;
    let biased = 1075 + exp - shift;
    if biased >= 1 {
        let biased = biased.min(2046);
        f64::from_bits(((biased as u64) << 52) | (mantissa & ((1u64 << 52) - 1)))
    } else {
        // 次正规：exp 必为 -1074，q 就是尾数位。
        f64::from_bits(q)
    }
}

/// `left / right` 的正确舍入结果；分母为零也在这里报。
pub(crate) fn divide_big_ints(
    instance: &Instance,
    left: &BigInt,
    right: &BigInt,
) -> Result<NonNull<Header>, ExecError> {
    if right.is_zero() {
        return Err(instance.raise_builtin_error("ZeroDivisionError", "division by zero"));
    }
    let negative = (left.signum() < 0) != (right.signum() < 0);
    let a = left.abs();
    let b = right.abs();
    if a.is_zero() {
        return Ok(instance.new_float(if negative { -0.0 } else { 0.0 }));
    }
    // `a >= (2**1024 - 2**970) * b` 时结果会舍入到无穷（参照算法）。
    let top = BigInt::from_u64(1)
        .shl(DBL_MAX_EXP as u64)
        .expect("1024 位可表示");
    let low = BigInt::from_u64(1)
        .shl((DBL_MAX_EXP - DBL_MANT_DIG - 1) as u64)
        .expect("970 位可表示");
    let threshold = top.sub(&low).mul(&b);
    if a.cmp(&threshold) != Ordering::Less {
        return Err(overflow(instance));
    }
    // 找整数 d 使 2^(d-1) <= a/b < 2^d。
    let mut d = a.bit_length() as i64 - b.bit_length() as i64;
    if d >= 0 {
        let shifted = b.shl(d as u64).ok_or_else(|| overflow(instance))?;
        if a.cmp(&shifted) != Ordering::Less {
            d += 1;
        }
    } else {
        let shifted = a.shl((-d) as u64).ok_or_else(|| overflow(instance))?;
        if shifted.cmp(&b) != Ordering::Less {
            d += 1;
        }
    }
    let exp = d.max(DBL_MIN_EXP) - DBL_MANT_DIG;
    let numerator = if exp < 0 {
        a.shl((-exp) as u64).ok_or_else(|| overflow(instance))?
    } else {
        a
    };
    let denominator = if exp > 0 {
        b.shl(exp as u64).ok_or_else(|| overflow(instance))?
    } else {
        b
    };
    let (mut q, remainder) = numerator
        .divmod_floor(&denominator)
        .ok_or_else(|| overflow(instance))?;
    let twice_remainder = remainder.shl(1).ok_or_else(|| overflow(instance))?;
    let compare = twice_remainder.cmp(&denominator);
    if compare == Ordering::Greater
        || (compare == Ordering::Equal
            && !q.bit_and(&BigInt::from_u64(1)).is_zero())
    {
        q = q.add(&BigInt::from_u64(1));
    }
    let q = q
        .to_i64()
        .and_then(|value| u64::try_from(value).ok())
        .ok_or_else(|| overflow(instance))?;
    let value = ldexp(q, exp);
    Ok(instance.new_float(if negative { -value } else { value }))
}
