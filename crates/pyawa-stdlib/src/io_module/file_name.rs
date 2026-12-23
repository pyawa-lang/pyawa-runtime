// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `FileIO.name` 只读属性：`open()` 时存了 `_name`（str ⇒ str、bytes ⇒ bytes）。

use super::*;

fn file_name_getter(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    let this = property_self(args)
        .ok_or_else(|| instance.raise_builtin_error("TypeError", "descriptor 'name' needs an argument"))?;
    attr_of(instance, this, "_name")
        .ok_or_else(|| instance.raise_builtin_error("AttributeError", "name"))
}

pub(crate) fn install_file_name_property(
    instance: &Instance,
    class: NonNull<pyawa_core::TypeObject>,
) {
    if let Some(property) = readonly_property(instance, file_name_getter as NativeFn) {
        instance.set_type_attribute(class, "name", property);
    }
}
