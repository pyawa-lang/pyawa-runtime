// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `object.__getstate__`（PEP 574 一族）：空实例字典与无实例字典都返回 `None`。

use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

/// 参照 3.11+ 的默认实现：非空实例字典给 `dict`；没有实例字典或字典为空给 `None`。
pub fn object_getstate_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(object) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__getstate__' needs an argument",
        ));
    };
    match crate::mounted_instance_dict(instance, object) {
        Some(mapping) => {
            if instance
                .dict_entries(mapping)
                .is_some_and(|entries| entries.is_empty())
            {
                Ok(instance.new_none())
            } else {
                Ok(instance.retain(mapping))
            }
        }
        None => Ok(instance.new_none()),
    }
}
