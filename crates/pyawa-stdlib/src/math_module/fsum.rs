// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math.fsum`：以 `2**-1074` 为单位精确累加，再按 IEEE 最近偶数舍入。

use super::*;
use core::cmp::Ordering;
use pyawa_core::bigint::BigInt;

fn finite_part(number: f64) -> BigInt {
    if number == 0.0 {
        return BigInt::zero();
    }
    let bits = number.to_bits();
    let negative = bits >> 63 == 1;
    let exponent = ((bits >> 52) & 0x7ff) as u64;
    let fraction = bits & ((1u64 << 52) - 1);
    let magnitude = if exponent == 0 {
        BigInt::from_u64(fraction)
    } else {
        BigInt::from_u64(fraction | (1u64 << 52))
            .shl(exponent - 1)
            .expect("有限浮点的指数不超过 2045")
    };
    if negative { magnitude.neg() } else { magnitude }
}

fn total_to_float(total: &BigInt) -> Result<f64, &'static str> {
    if total.is_zero() {
        return Ok(0.0);
    }
    let negative = total.signum() < 0;
    let magnitude = total.abs();
    let bits = magnitude.bit_length();
    if bits > 2098 {
        return Err("intermediate overflow in fsum");
    }
    if bits <= 52 {
        let bits = magnitude.to_u64().ok_or("fsum: 尾数超出 u64")?;
        let value = f64::from_bits(bits);
        return Ok(if negative { -value } else { value });
    }
    let shift = bits - 53;
    let top_big = magnitude.shr(shift);
    let mut top = top_big.to_u64().ok_or("fsum: 高位超出 u64")?;
    if shift > 0 {
        let remainder = magnitude
            .sub(&top_big.shl(shift).ok_or("fsum: 移位溢出")?);
        let half = BigInt::from_u64(1)
            .shl(shift - 1)
            .ok_or("fsum: 半位溢出")?;
        let round_up = match remainder.cmp(&half) {
            Ordering::Greater => true,
            Ordering::Less => false,
            Ordering::Equal => top & 1 == 1,
        };
        if round_up {
            top += 1;
        }
    }
    let (exponent_field, fraction) = if top == (1u64 << 53) {
        (bits - 51, 0u64)
    } else {
        (bits - 52, top & ((1u64 << 52) - 1))
    };
    if exponent_field > 2046 {
        return Err("intermediate overflow in fsum");
    }
    let sign = if negative { 1u64 << 63 } else { 0 };
    Ok(f64::from_bits(
        sign | (exponent_field << 52) | fraction,
    ))
}

pub(crate) fn fsum_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "fsum() takes no keyword arguments",
        ));
    }
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("fsum() takes exactly one argument ({} given)", args.len()),
        ));
    }
    let iterator = instance.iter_object(args[0])?;
    let mut total = BigInt::zero();
    let mut nan_seen = false;
    let mut positive_infinity = false;
    let mut negative_infinity = false;
    loop {
        match instance.advance_iterator(iterator) {
            Ok(Some(value)) => {
                let outcome = real_argument(instance, value);
                instance.release(value);
                let number = match outcome {
                    Ok(number) => number,
                    Err(error) => {
                        instance.release(iterator);
                        return Err(error);
                    }
                };
                if number.is_nan() {
                    nan_seen = true;
                } else if number.is_infinite() {
                    if number.is_sign_negative() {
                        negative_infinity = true;
                    } else {
                        positive_infinity = true;
                    }
                } else {
                    total = total.add(&finite_part(number));
                }
            }
            Ok(None) => break,
            Err(error) => {
                instance.release(iterator);
                return Err(error);
            }
        }
    }
    instance.release(iterator);
    if nan_seen {
        return Ok(instance.new_float(f64::NAN));
    }
    if positive_infinity && negative_infinity {
        return Err(instance.raise_builtin_error("ValueError", "-inf + inf in fsum"));
    }
    if positive_infinity {
        return Ok(instance.new_float(f64::INFINITY));
    }
    if negative_infinity {
        return Ok(instance.new_float(f64::NEG_INFINITY));
    }
    match total_to_float(&total) {
        Ok(value) => Ok(instance.new_float(value)),
        Err(message) => Err(instance.raise_builtin_error("OverflowError", message)),
    }
}
