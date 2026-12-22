// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math.gamma` / `math.lgamma`：Cephes 有理逼近与 Stirling 展开（公共领域算法）。

use super::*;

const P: [f64; 7] = [
    1.60119522476751861407e-4,
    1.19135147006586384913e-3,
    1.04213797561761569935e-2,
    4.76367800457137231464e-2,
    2.07448227648435975150e-1,
    4.94214826801497100753e-1,
    9.99999999999999996796e-1,
];
const Q: [f64; 8] = [
    -2.31581873324120129819e-5,
    5.39605580493303397842e-4,
    -4.45641913851797240494e-3,
    1.18139785222060435552e-2,
    3.58236398605498653373e-2,
    -2.34591795718243348568e-1,
    7.14304917030273074085e-2,
    1.00000000000000000320e0,
];
const A: [f64; 5] = [
    8.11614167470508450300e-4,
    -5.95061904284301438324e-4,
    7.93650340457716943945e-4,
    -2.77777777730099687205e-3,
    8.33333333333331927722e-2,
];
const B: [f64; 6] = [
    -1.37825152569120859100e3,
    -3.88016315134637840924e4,
    -3.31612992738871184744e5,
    -1.16237097492762307383e6,
    -1.72173700820839662146e6,
    -8.53555664245765465627e5,
];
const C: [f64; 6] = [
    -3.51815701436523470549e2,
    -1.70642106651881159223e4,
    -2.20528590553854454839e5,
    -1.13933444367982507207e6,
    -2.53252307177582951285e6,
    -2.01889141433532773231e6,
];
const STIR: [f64; 5] = [
    7.87311395793093628397e-4,
    -2.29549961613378126380e-4,
    -2.68132617805781232825e-3,
    3.47222221605458667310e-3,
    8.33333333333482257126e-2,
];
const MAX_GAMMA: f64 = 171.624376956302725;
const MAX_STIR: f64 = 143.01608;
const SQRT_2PI: f64 = 2.50662827463100050242;
const LOG_SQRT_2PI: f64 = 0.91893853320467274178;
const LOG_PI: f64 = 1.14472988584940017414;
const EULER_GAMMA: f64 = 0.5772156649015329;

#[derive(Clone, Copy)]
enum GammaError {
    Domain,
    Overflow,
}

fn polevl(x: f64, coefficients: &[f64]) -> f64 {
    let mut result = coefficients[0];
    for coefficient in &coefficients[1..] {
        result = result * x + coefficient;
    }
    result
}

fn p1evl(x: f64, coefficients: &[f64]) -> f64 {
    let mut result = x + coefficients[0];
    for coefficient in &coefficients[1..] {
        result = result * x + coefficient;
    }
    result
}

fn stirf(x: f64) -> f64 {
    let w = 1.0 / x;
    let w = 1.0 + w * polevl(w, &STIR);
    let y = x.exp();
    let y = if x > MAX_STIR {
        let v = x.powf(0.5 * x - 0.25);
        v * (v / y)
    } else {
        x.powf(x - 0.5) / y
    };
    SQRT_2PI * y * w
}

fn gamma_small(z: f64, x: f64) -> Result<f64, GammaError> {
    if x == 0.0 {
        return Err(GammaError::Domain);
    }
    let result = z / ((1.0 + EULER_GAMMA * x) * x);
    if result.is_infinite() {
        return Err(GammaError::Overflow);
    }
    Ok(result)
}

fn gamma_value(x: f64) -> Result<f64, GammaError> {
    if x.is_nan() {
        return Ok(x);
    }
    if x == f64::INFINITY {
        return Ok(f64::INFINITY);
    }
    if x == f64::NEG_INFINITY || x == 0.0 || (x < 0.0 && x.fract() == 0.0) {
        return Err(GammaError::Domain);
    }
    let q = x.abs();
    if q > 33.0 {
        if x < 0.0 {
            let mut p = q.floor();
            if p == q {
                return Err(GammaError::Domain);
            }
            let sign = if (p as i64) & 1 == 0 { -1.0 } else { 1.0 };
            let mut z = q - p;
            if z > 0.5 {
                p += 1.0;
                z = p - q;
            }
            let z = q * (core::f64::consts::PI * z).sin();
            if z == 0.0 {
                return Err(GammaError::Overflow);
            }
            let z = z.abs();
            if q > MAX_GAMMA {
                let magnitude = lgamma_value(x)?.exp();
                if magnitude.is_infinite() {
                    return Err(GammaError::Overflow);
                }
                return Ok(sign * magnitude);
            }
            let value = (core::f64::consts::PI / z) / stirf(q);
            let result = sign * value;
            if result.is_infinite() {
                return Err(GammaError::Overflow);
            }
            return Ok(result);
        }
        if x > MAX_GAMMA {
            return Err(GammaError::Overflow);
        }
        let result = stirf(x);
        if result.is_infinite() {
            return Err(GammaError::Overflow);
        }
        return Ok(result);
    }
    let mut z = 1.0;
    let mut value = x;
    while value >= 3.0 {
        value -= 1.0;
        z *= value;
    }
    while value < 0.0 {
        if value > -1.0e-9 {
            return gamma_small(z, value);
        }
        z /= value;
        value += 1.0;
    }
    while value < 2.0 {
        if value < 1.0e-9 {
            return gamma_small(z, value);
        }
        z /= value;
        value += 1.0;
    }
    if value == 2.0 {
        return Ok(z);
    }
    value -= 2.0;
    let result = z * polevl(value, &P) / polevl(value, &Q);
    if result.is_infinite() {
        return Err(GammaError::Overflow);
    }
    Ok(result)
}

fn lgamma_value(x: f64) -> Result<f64, GammaError> {
    if x.is_nan() {
        return Ok(x);
    }
    if x.is_infinite() {
        return Ok(f64::INFINITY);
    }
    if x == 0.0 || (x < 0.0 && x.fract() == 0.0) {
        return Err(GammaError::Domain);
    }
    if x < -34.0 {
        let q = -x;
        let w = lgamma_value(q)?;
        let p = q.floor();
        if p == q {
            return Err(GammaError::Domain);
        }
        let mut z = q - p;
        if z > 0.5 {
            z = 1.0 - z;
        }
        z = q * (core::f64::consts::PI * z).sin();
        if z == 0.0 {
            return Err(GammaError::Overflow);
        }
        let result = LOG_PI - z.abs().ln() - w;
        if result.is_infinite() {
            return Err(GammaError::Overflow);
        }
        return Ok(result);
    }
    if x > 0.0 && x < 0.5 {
        return lgamma_value(x + 1.0).map(|base| base - x.ln());
    }
    if x > -0.5 && x < 0.0 {
        return lgamma_value(x + 1.0).map(|base| base - (-x).ln());
    }
    if x < 13.0 {
        let mut z = 1.0;
        let mut p = 0.0;
        let mut u = x;
        while u >= 3.0 {
            p -= 1.0;
            u = x + p;
            z *= u;
        }
        while u < 2.0 {
            if u == 0.0 {
                return Err(GammaError::Domain);
            }
            z /= u;
            p += 1.0;
            u = x + p;
        }
        if z < 0.0 {
            z = -z;
        }
        if u == 2.0 {
            return Ok(z.ln());
        }
        p -= 2.0;
        let shifted = x + p;
        let result = z.ln() + shifted * polevl(shifted, &B) / p1evl(shifted, &C);
        if result.is_infinite() {
            return Err(GammaError::Overflow);
        }
        return Ok(result);
    }
    let ln_x = x.ln();
    let mut result = x * (ln_x - 1.0) - 0.5 * ln_x + LOG_SQRT_2PI;
    if x > 1.0e8 {
        if result.is_infinite() {
            return Err(GammaError::Overflow);
        }
        return Ok(result);
    }
    let p = 1.0 / (x * x);
    if x >= 1000.0 {
        result += ((7.9365079365079365079365e-4 * p - 2.7777777777777777777778e-3) * p
            + 0.0833333333333333333333)
            / x;
    } else {
        result += polevl(p, &A) / x;
    }
    if result.is_infinite() {
        return Err(GammaError::Overflow);
    }
    Ok(result)
}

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

fn domain_error(instance: &Instance, value: f64) -> ExecError {
    instance.raise_builtin_error(
        "ValueError",
        &format!("expected a noninteger or positive integer, got {value:?}"),
    )
}

pub(crate) fn gamma_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = one_float(instance, args, "gamma")?;
    match gamma_value(value) {
        Ok(result) => Ok(instance.new_float(result)),
        Err(GammaError::Domain) => Err(domain_error(instance, value)),
        Err(GammaError::Overflow) => {
            Err(instance.raise_builtin_error("OverflowError", "math range error"))
        }
    }
}

pub(crate) fn lgamma_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = one_float(instance, args, "lgamma")?;
    match lgamma_value(value) {
        Ok(result) => Ok(instance.new_float(result)),
        Err(GammaError::Domain) => Err(domain_error(instance, value)),
        Err(GammaError::Overflow) => {
            Err(instance.raise_builtin_error("OverflowError", "math range error"))
        }
    }
}
