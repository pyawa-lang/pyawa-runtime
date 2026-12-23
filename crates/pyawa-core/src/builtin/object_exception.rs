// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 异常对象的 `__reduce__` 形状：`(类型, args[, state])`。

use crate::{Header, HotId, Instance};
use core::ptr::NonNull;

/// 若 `object` 是 `BaseException` 子类，返回 CPython 形状的 reduce 元组。
pub(crate) fn exception_reduce(
    instance: &Instance,
    object: NonNull<Header>,
    ty: NonNull<crate::TypeObject>,
) -> Option<NonNull<Header>> {
    let base_exception = instance.hot_type(HotId::BaseException)?;
    if !instance.is_subtype(ty, base_exception) {
        return None;
    }
    let exception = unsafe {
        &*object.as_ptr().cast::<crate::builtin_objects::ExceptionObject>()
    };
    let borrowed_args = exception.args();
    let mut args_values = Vec::with_capacity(borrowed_args.len());
    for item in borrowed_args {
        args_values.push(instance.retain(item));
    }
    let args_tuple = instance.new_tuple(args_values);
    let reserved = [
        "args",
        "__traceback__",
        "__cause__",
        "__context__",
        "__suppress_context__",
    ];
    let mut attributes = Vec::new();
    if let Some(mapping) = crate::executor::protocol::instance_attributes(instance, object) {
        if let Some(entries) = instance.dict_entries(mapping) {
            for (key, value) in entries {
                if instance
                    .text_of(key)
                    .is_some_and(|name| reserved.contains(&name))
                {
                    continue;
                }
                attributes.push((instance.retain(key), instance.retain(value)));
            }
        }
    }
    let mut result = vec![instance.retain(ty.cast::<Header>()), args_tuple];
    if !attributes.is_empty() {
        let state = instance.new_dict();
        for (key, value) in attributes {
            instance.dict_insert_raw(state, key, value);
        }
        result.push(state);
    }
    Some(instance.new_tuple(result))
}
