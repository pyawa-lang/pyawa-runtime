// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `hypot` 的精确舍入路径：安全指数范围内用任意精度整数算 `sqrt(x^2+y^2)`。

use pyawa_core::bigint::BigInt;

fn integer_sqrt(value: &BigInt) -> BigInt {
    if value.is_zero() {
        return BigInt::zero();
    }
    let bits = value.bit_length();
    let two = BigInt::from_i64(2);
    let mut guess = two.pow_u32(((bits + 1) / 2) as u32);
    loop {
        let (quotient, _) = value
            .divmod_floor(&guess)
            .unwrap_or((BigInt::zero(), BigInt::zero()));
        let (next, _) = guess
            .add(&quotient)
            .divmod_floor(&two)
            .unwrap_or((BigInt::zero(), BigInt::zero()));
        if next.cmp(&guess) != core::cmp::Ordering::Less {
            break;
        }
        guess = next;
    }
    guess
}

fn decompose(value: f64) -> (BigInt, i64) {
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i64;
    let fraction = bits & ((1u64 << 52) - 1);
    if exponent == 0 {
        (BigInt::from_u64(fraction), -1074)
    } else {
        (
            BigInt::from_u64(fraction | (1u64 << 52)),
            exponent - 1075,
        )
    }
}

fn exponent_of(value: f64) -> i32 {
    let field = ((value.to_bits() >> 52) & 0x7ff) as i32;
    if field == 0 { -1023 } else { field - 1023 }
}

fn safe_pair(x: f64, y: f64) -> bool {
    let max = x.abs().max(y.abs());
    let min = x.abs().min(y.abs());
    let max_exp = exponent_of(max);
    let min_exp = exponent_of(min);
    (-500..=500).contains(&max_exp) && min_exp >= max_exp - 100
}

fn scale_by_pow2(value: f64, exponent: i64) -> f64 {
    if (-1022..=1023).contains(&exponent) {
        value * f64::from_bits(((exponent + 1023) as u64) << 52)
    } else if exponent > 1023 {
        f64::INFINITY
    } else {
        0.0
    }
}

fn exact_hypot(x: f64, y: f64) -> f64 {
    let (mx, ex) = decompose(x);
    let (my, ey) = decompose(y);
    let ex2 = 2 * ex;
    let ey2 = 2 * ey;
    let common = ex2.min(ey2);
    let first = mx
        .mul(&mx)
        .shl((ex2 - common) as u64)
        .unwrap_or_else(BigInt::zero);
    let second = my
        .mul(&my)
        .shl((ey2 - common) as u64)
        .unwrap_or_else(BigInt::zero);
    let sum = first.add(&second);
    if sum.is_zero() {
        return 0.0;
    }
    let bits = sum.bit_length();
    let sqrt_bits = (bits + 1) / 2;
    let shift = 80u64.saturating_sub(sqrt_bits);
    let scaled = sum.shl(2 * shift).unwrap_or_else(BigInt::zero);
    let root = integer_sqrt(&scaled).to_f64();
    scale_by_pow2(root, common / 2 - shift as i64)
}

pub(crate) fn hypot_two(x: f64, y: f64) -> f64 {
    if !x.is_finite() || !y.is_finite() {
        return x.hypot(y);
    }
    let ax = x.abs();
    let ay = y.abs();
    if ax == 0.0 || ay == 0.0 {
        return ax.max(ay);
    }
    if !safe_pair(ax, ay) {
        return x.hypot(y);
    }
    exact_hypot(ax, ay)
}
