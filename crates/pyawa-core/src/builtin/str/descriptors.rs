// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `str` 方法的类型级描述符入口。

use super::str_strip_native;
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

/// `str.strip` 的类型级入口：未绑定时第一个位置实参是接收者。
pub(crate) fn str_strip_descriptor(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let (receiver, rest) = match (bound, args.split_first()) {
        (Some(receiver), _) => (receiver, args),
        (None, Some((first, rest))) => (*first, rest),
        (None, None) => {
            return Err(instance.raise_builtin_error(
                "TypeError",
                "descriptor 'strip' of 'str' object needs an argument",
            ))
        }
    };
    str_strip_native(instance, Some(receiver), rest, kwargs)
}
