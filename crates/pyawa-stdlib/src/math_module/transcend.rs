// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `math` 的指数/三角函数（含域检查与溢出）。

use super::*;

pub(crate) fn exp_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let value = float_argument(instance, args, "exp")?;
    let result = value.exp();
    if result.is_infinite() && value.is_finite() {
        return Err(instance.raise_builtin_error("OverflowError", "math range error"));
    }
    Ok(instance.new_float(result))
}
fn trig_native(
    instance: &Instance,
    args: &[NonNull<Header>],
    name: &str,
    operation: fn(f64) -> f64,
) -> Result<NonNull<Header>, ExecError> {
    let value = float_argument(instance, args, name)?;
    if value.is_infinite() {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &format!("expected a finite input, got {value:?}"),
        ));
    }
    Ok(instance.new_float(operation(value)))
}
pub(crate) fn sin_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    trig_native(instance, args, "sin", f64::sin)
}
pub(crate) fn cos_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    trig_native(instance, args, "cos", f64::cos)
}
pub(crate) fn tan_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    trig_native(instance, args, "tan", f64::tan)
}
