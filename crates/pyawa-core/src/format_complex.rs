// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `complex.__format__` 的格式化引擎（round 52；从 `format.rs` 拆出，保持单文件 ≤800 行）。
use crate::format::{format_float, pad, Spec, SpecError};

/// `complex.__format__` 的引擎：无类型无精度用复数最短 repr（整数不带 `.0`），无类型有精度用
/// `g` 风格，显式类型按 `f`／`e`／`g`／`n` 等分量格式化；宽度/填充/对齐加在整体上。
pub fn format_complex(real: f64, imag: f64, spec: &Spec) -> Result<String, SpecError> {
    if let Some(code) = spec.ty {
        if !matches!(code, 'f' | 'F' | 'e' | 'E' | 'g' | 'G' | 'n') {
            return Err(SpecError::UnknownCode(code));
        }
    }
    if spec.zero || (spec.fill_explicit && spec.fill == '0') {
        return Err(SpecError::ComplexZeroPadding);
    }
    if spec.align == Some('=') {
        return Err(SpecError::ComplexEqualsAlignment);
    }
    let has_type = spec.ty.is_some();
    let omit_real = !has_type && real == 0.0 && !real.is_sign_negative();
    let real_text = if omit_real {
        String::new()
    } else {
        complex_component(real, spec.sign, spec)?
    };
    // 实部不显示时，符号选项落到虚部；否则虚部总带固有符号（正号也显示）。
    let imag_sign = if omit_real { spec.sign } else { Some('+') };
    let imag_text = complex_component(imag, imag_sign, spec)?;
    let body = if has_type {
        format!("{real_text}{imag_text}j")
    } else if omit_real {
        format!("{imag_text}j")
    } else {
        format!("({real_text}{imag_text}j)")
    };
    // complex 不允许 zero/`=`，这里只做宽度、填充、左右/居中对齐（默认右对齐）。
    Ok(pad(body, spec, true))
}

/// 单个复分量的格式化：无类型且无精度 ⇒ 复数 repr 形态；无类型有精度 ⇒ g 形态；
/// 其余（含 `n`）⇒ 显式/显式映射后的类型。
fn complex_component(value: f64, sign: Option<char>, spec: &Spec) -> Result<String, SpecError> {
    let mut part = *spec;
    part.fill = ' ';
    part.fill_explicit = false;
    part.align = None;
    part.width = None;
    part.zero = false;
    part.sign = sign;
    match spec.ty {
        None if spec.precision.is_some() => {
            part.ty = Some('g');
            format_float(value, &part)
        }
        None => complex_repr_component(value, &part, spec.alternate),
        Some('n') => {
            if let Some(separator) = spec.grouping.or(spec.grouping_fraction) {
                return Err(SpecError::GroupingWithType(separator, 'n'));
            }
            part.ty = Some('g');
            format_float(value, &part)
        }
        Some(_) => format_float(value, &part),
    }
}

/// 无类型、无精度的复分量：参照复数 repr 用最短往返，整数不带 `.0`；`#` 再补小数点。
fn complex_repr_component(
    value: f64,
    part: &Spec,
    alternate: bool,
) -> Result<String, SpecError> {
    let text = format_float(value, part)?;
    if !value.is_finite() {
        return Ok(text);
    }
    let (mantissa, exponent) = match text.find(['e', 'E']) {
        Some(index) => (&text[..index], &text[index..]),
        None => (text.as_str(), ""),
    };
    let mut mantissa = mantissa.to_owned();
    if mantissa.ends_with(".0") {
        mantissa.truncate(mantissa.len() - 2);
    }
    if alternate && !mantissa.contains('.') {
        mantissa.push('.');
    }
    Ok(format!("{mantissa}{exponent}"))
}
