// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 精确的 `BigInt` ↔ `f64` 比较（round 54；不把整数折成 f64，避免巨大整数与 inf／精度问题）。

use super::BigInt;
use core::cmp::Ordering;

impl BigInt {
    /// 比较 `self` 与 `value`；`value` 为 NaN 时返回 `None`。
    pub fn cmp_f64(&self, value: f64) -> Option<Ordering> {
        if value.is_nan() {
            return None;
        }
        if value == f64::INFINITY {
            return Some(Ordering::Less);
        }
        if value == f64::NEG_INFINITY {
            return Some(Ordering::Greater);
        }
        let bits = value.to_bits();
        let negative = bits >> 63 != 0;
        let exponent_bits = ((bits >> 52) & 0x7FF) as i32;
        let fraction = bits & ((1u64 << 52) - 1);
        let (mantissa, exponent) = if exponent_bits == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1u64 << 52), exponent_bits - 1023 - 52)
        };
        let float_sign = if value == 0.0 {
            0
        } else if negative {
            -1
        } else {
            1
        };
        let int_sign = self.signum();
        if int_sign == 0 && float_sign == 0 {
            return Some(Ordering::Equal);
        }
        if int_sign == 0 {
            return Some(if float_sign > 0 {
                Ordering::Less
            } else {
                Ordering::Greater
            });
        }
        if float_sign == 0 {
            return Some(if int_sign > 0 {
                Ordering::Greater
            } else {
                Ordering::Less
            });
        }
        let magnitude = self.abs();
        let magnitude_cmp = if exponent >= 0 {
            let exact = BigInt::from_u64(mantissa)
                .shl(exponent as u64)
                .expect("float 的有效位不超过约 1024 位");
            magnitude.cmp(&exact)
        } else {
            let shift = (-exponent) as u64;
            if shift >= 64 {
                if magnitude.is_zero() {
                    if mantissa == 0 {
                        Ordering::Equal
                    } else {
                        Ordering::Less
                    }
                } else {
                    Ordering::Greater
                }
            } else {
                let quotient = mantissa >> shift;
                let remainder = mantissa & ((1u64 << shift) - 1);
                match magnitude.cmp(&BigInt::from_u64(quotient)) {
                    Ordering::Equal if remainder != 0 => Ordering::Less,
                    other => other,
                }
            }
        };
        Some(if int_sign == float_sign {
            if int_sign > 0 {
                magnitude_cmp
            } else {
                magnitude_cmp.reverse()
            }
        } else if int_sign > 0 {
            Ordering::Greater
        } else {
            Ordering::Less
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cmp::Ordering;

    #[test]
    fn float_comparison_is_exact_and_handles_specials() {
        assert_eq!(BigInt::from_i64(1).cmp_f64(1.5), Some(Ordering::Less));
        assert_eq!(BigInt::from_i64(2).cmp_f64(1.5), Some(Ordering::Greater));
        assert_eq!(BigInt::from_i64(1).cmp_f64(1.0), Some(Ordering::Equal));
        assert_eq!(BigInt::from_i64(-2).cmp_f64(-1.5), Some(Ordering::Less));
        assert_eq!(BigInt::from_i64(0).cmp_f64(-0.0), Some(Ordering::Equal));
        assert_eq!(
            BigInt::from_i64(0).cmp_f64(f64::INFINITY),
            Some(Ordering::Less)
        );
        assert_eq!(
            BigInt::from_i64(0).cmp_f64(f64::NEG_INFINITY),
            Some(Ordering::Greater)
        );
        assert_eq!(BigInt::from_i64(0).cmp_f64(f64::NAN), None);
        let huge = BigInt::from_u64(1).shl(20000).expect("shift");
        assert_eq!(huge.cmp_f64(f64::MAX), Some(Ordering::Greater));
    }
}
