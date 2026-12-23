// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `bytearray.copy`（实例与类型级 `copy.copy(bytearray)` 共用）。

use super::objects::bytearray_new;
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

pub fn bytearray_copy_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "copy() takes no keyword arguments",
        ));
    }
    let (this, rest) = match bound {
        Some(this) => (this, args),
        None => match args.split_first() {
            Some((this, rest)) => (*this, rest),
            None => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "descriptor 'copy' of 'bytearray' object needs an argument",
                ))
            }
        },
    };
    if !rest.is_empty() {
        return Err(instance.raise_builtin_error("TypeError", "bytearray.copy() takes no arguments"));
    }
    let ty = instance.type_of(this);
    if instance.type_name(ty) != "bytearray" {
        let name = instance.type_name(ty);
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("descriptor 'copy' for 'bytearray' objects doesn't apply to a '{name}' object"),
        ));
    }
    bytearray_new(ty, &[this], instance)
}
