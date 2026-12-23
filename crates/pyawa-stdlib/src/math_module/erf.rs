// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math.erf` / `math.erfc`：Cephes 有理逼近（公共领域算法）。


const P: [f64; 9] = [
    2.46196981473530512524e-10,
    5.64189564831068821977e-1,
    7.46321056442269912687e0,
    4.86371970985681366614e1,
    1.96520832956077098242e2,
    5.26445194995477358631e2,
    9.34528527171957607540e2,
    1.02755188689515710272e3,
    5.57535335369399327526e2,
];
const Q: [f64; 8] = [
    1.32281951154744992508e1,
    8.67072140885989742329e1,
    3.54937778887819891062e2,
    9.75708501743205489753e2,
    1.82390916687909736289e3,
    2.24633760818710981792e3,
    1.65666309194161350182e3,
    5.57535340817727675546e2,
];
const R: [f64; 6] = [
    5.64189583547755073984e-1,
    1.27536670759978104416e0,
    5.01905042251180477414e0,
    6.16021097993053585195e0,
    7.40974269950448939160e0,
    2.97886665372100240670e0,
];
const S: [f64; 6] = [
    2.26052863220117276590e0,
    9.39603524938001434673e0,
    1.20489539808096656605e1,
    1.70814450747565897222e1,
    9.60896809063285878198e0,
    3.36907645100081516050e0,
];
const T: [f64; 5] = [
    9.60497373987051638749e0,
    9.00260197203842689217e1,
    2.23200534594684319226e3,
    7.00332514112805075473e3,
    5.55923013010394962768e4,
];
const U: [f64; 5] = [
    3.35617141647503099647e1,
    5.21357949780152679795e2,
    4.59432382970980127987e3,
    2.26290000613890934246e4,
    4.92673942608635921086e4,
];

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

pub(crate) fn erf_value(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return if x.is_sign_negative() { -1.0 } else { 1.0 };
    }
    if x.abs() > 1.0 {
        return 1.0 - erfc_value(x);
    }
    let squared = x * x;
    x * polevl(squared, &T) / p1evl(squared, &U)
}

pub(crate) fn erfc_value(a: f64) -> f64 {
    if a.is_nan() {
        return a;
    }
    if a.is_infinite() {
        return if a.is_sign_negative() { 2.0 } else { 0.0 };
    }
    let x = a.abs();
    if x < 1.0 {
        return 1.0 - erf_value(a);
    }
    // 极大参数：`a*a` 与 R/S 会溢出；结果只能是 0 或 2。
    if x > 1.0e8 {
        return if a < 0.0 { 2.0 } else { 0.0 };
    }
    let z = (-a * a).exp();
    let (p, q) = if x < 8.0 {
        (polevl(x, &P), p1evl(x, &Q))
    } else {
        (polevl(x, &R), p1evl(x, &S))
    };
    let mut y = (z * p) / q;
    if a < 0.0 {
        y = 2.0 - y;
    }
    y
}
