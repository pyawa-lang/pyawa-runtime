// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `types.FunctionType(...)`：`function.__new__`（annotationlib 等重建函数用）。

use super::*;
use core::cell::RefCell;

pub fn function_dunder_new_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(class) = args.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "function.__new__() missing required argument 'cls'",
        ));
    };
    let positional = &args[1..];
    if positional.len() > 6 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "function() takes at most 6 arguments",
        ));
    }
    let mut code: Option<NonNull<Header>> = None;
    let mut globals: Option<NonNull<Header>> = None;
    let mut name: Option<NonNull<Header>> = None;
    let mut argdefs: Option<NonNull<Header>> = None;
    let mut closure: Option<NonNull<Header>> = None;
    let mut kwdefaults: Option<NonNull<Header>> = None;
    for (index, value) in positional.iter().enumerate() {
        match index {
            0 => code = Some(*value),
            1 => globals = Some(*value),
            2 => name = Some(*value),
            3 => argdefs = Some(*value),
            4 => closure = Some(*value),
            5 => kwdefaults = Some(*value),
            _ => {}
        }
    }
    for (key, value) in kwargs {
        let Some(text) = instance.text_of(*key) else {
            return Err(instance.raise_builtin_error(
                "TypeError",
                "function() keywords must be strings",
            ));
        };
        let slot = match text {
            "code" => &mut code,
            "globals" => &mut globals,
            "name" => &mut name,
            "argdefs" => &mut argdefs,
            "closure" => &mut closure,
            "kwdefaults" => &mut kwdefaults,
            other => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("function() got an unexpected keyword argument '{other}'"),
                ))
            }
        };
        if slot.is_some() {
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("function() got multiple values for argument '{text}'"),
            ));
        }
        *slot = Some(*value);
    }
    let Some(code) = code else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "function() missing required argument 'code'",
        ));
    };
    let Some(globals) = globals else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "function() missing required argument 'globals'",
        ));
    };
    let code_type = instance
        .hot_type(HotId::CodeObject)
        .expect("code 已在引导期登记");
    if instance.type_of(code) != code_type {
        return Err(instance.raise_builtin_error("TypeError", "function() argument 'code' must be code"));
    }
    if !instance
        .hot_type(HotId::Dict)
        .is_some_and(|dict| instance.is_subtype(instance.type_of(globals), dict))
    {
        return Err(instance.raise_builtin_error("TypeError", "function() argument 'globals' must be a dict"));
    }
    let none = instance.singletons().none();
    let name_value = match name {
        Some(value) if value != none => {
            let Some(text) = instance.text_of(value) else {
                return Err(instance.raise_builtin_error("TypeError", "function() argument 'name' must be a str"));
            };
            if text.is_empty() {
                return Err(instance.raise_builtin_error("ValueError", "function() argument 'name' must not be empty"));
            }
            Some(value)
        }
        _ => None,
    };
    let defaults: Vec<NonNull<Header>> = match argdefs {
        Some(value) if value != none => {
            let Some(items) = instance.tuple_items(value) else {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "function() argument 'argdefs' must be a tuple",
                ));
            };
            items.iter().map(|item| instance.retain(*item)).collect()
        }
        _ => Vec::new(),
    };
    let closure_values: Vec<NonNull<Header>> = match closure {
        Some(value) if value != none => {
            let Some(items) = instance.tuple_items(value) else {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "function() argument 'closure' must be a tuple",
                ));
            };
            items.iter().map(|item| instance.retain(*item)).collect()
        }
        _ => Vec::new(),
    };
    let kwdefaults_value = match kwdefaults {
        Some(value) if value != none => {
            if !instance
                .hot_type(HotId::Dict)
                .is_some_and(|dict| instance.is_subtype(instance.type_of(value), dict))
            {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "function() argument 'kwdefaults' must be a dict",
                ));
            }
            Some(instance.retain(value))
        }
        _ => None,
    };
    let code = instance.retain(code);
    let globals = instance.retain(globals);
    let function = instance
        .alloc(FunctionObject::new(
            class.cast::<crate::TypeObject>(),
            code,
            defaults,
            kwdefaults_value,
            RefCell::new(Some(globals)),
            RefCell::new(closure_values),
            RefCell::new(None),
            RefCell::new(None),
        ))
        .into_raw()
        .cast::<Header>();
    if let Some(name) = name_value {
        crate::executor::attribute::attribute_write(instance, function, "__name__", name)?;
    }
    Ok(function)
}

/// function 类型的 `new` 槽兜底（类型调用先要求这个槽；关键字形态由 `__new__` 处理）。
pub unsafe fn function_construct(
    class: NonNull<crate::TypeObject>,
    args: &[NonNull<Header>],
    instance: &Instance,
) -> Result<NonNull<Header>, crate::ExecError> {
    let mut all: Vec<NonNull<Header>> = Vec::with_capacity(args.len() + 1);
    all.push(class.cast::<Header>());
    all.extend_from_slice(args);
    function_dunder_new_native(instance, None, &all, &[])
}
