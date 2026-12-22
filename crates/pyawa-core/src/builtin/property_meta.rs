// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `property` 的构造、属性拷贝、命名与错误显示（从 `property.rs` 拆出）。

use crate::HotId;
use crate::builtin_objects::{bound_property, PropertyObject, PropertySlot};
use crate::header::Header;
use crate::instance::Instance;
use crate::executor::{attribute_lookup_with_getattr, Attribute};
use core::ptr::NonNull;

/// `property.__init__(fget=None, fset=None, fdel=None, doc=None)`。
pub(crate) fn property_init_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let (target, rest) = match bound {
        Some(target) => (target, args),
        None => {
            let Some((target, rest)) = args.split_first() else {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "property.__init__() missing self",
                ));
            };
            (*target, rest)
        }
    };
    if !instance
        .hot_type(HotId::Property)
        .is_some_and(|base| instance.is_subtype(instance.type_of(target), base))
    {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__init__' for 'property' objects doesn't apply to this object",
        ));
    }
    if !crate::builtin_objects::builtin_wrapper_layout_ok(
        instance,
        target,
        "property",
        core::mem::size_of::<PropertyObject>(),
    ) {
        return Err(crate::builtin_objects::wrapper_layout_unsupported(
            instance, target, "property",
        ));
    }
    if rest.len() > 4 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "property() takes at most 4 arguments ({} given)",
                rest.len()
            ),
        ));
    }
    let none = instance.singletons().none();
    let mut slots: [Option<NonNull<Header>>; 4] = [None; 4];
    let mut keyword_set = [false; 4];
    for (index, value) in rest.iter().enumerate() {
        slots[index] = Some(*value);
    }
    for (key, value) in kwargs {
        let Some(key_text) = instance.text_of(*key) else {
            return Err(instance.raise_builtin_error(
                "TypeError",
                "keywords must be strings",
            ));
        };
        let index = match key_text {
            "fget" => 0,
            "fset" => 1,
            "fdel" => 2,
            "doc" => 3,
            _ => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("property() got an unexpected keyword argument '{key_text}'"),
                ));
            }
        };
        if keyword_set[index] {
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("property() got multiple values for argument '{key_text}'"),
            ));
        }
        if slots[index].is_some() {
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!(
                    "argument for property() given by name ('{key_text}') and position ({})",
                    index + 1
                ),
            ));
        }
        keyword_set[index] = true;
        slots[index] = Some(*value);
    }
    property_initialize(
        instance,
        target,
        slots[0].unwrap_or(none),
        slots[1].unwrap_or(none),
        slots[2].unwrap_or(none),
        slots[3],
    )?;
    Ok(instance.retain(none))
}

fn attribute_get_full(
    instance: &Instance,
    object: NonNull<Header>,
    name: &str,
) -> Result<Option<NonNull<Header>>, crate::ExecError> {
    match attribute_lookup_with_getattr(instance, object, name) {
        Ok(Attribute::Owned(value)) => Ok(Some(value)),
        Ok(Attribute::Value(value)) => {
            instance.retain(value);
            Ok(Some(value))
        }
        Ok(Attribute::Method { function, this }) => {
            instance.retain(function);
            instance.retain(this);
            let method = instance.alloc(crate::builtin_objects::MethodObject::new(
                instance.hot_type(HotId::Method).expect("method 已登记"),
                function,
                this,
            ));
            Ok(Some(method.into_raw().cast::<Header>()))
        }
        Err(crate::ExecError::Raised { exception }) => {
            if exception_is(instance, exception.get(), "AttributeError") {
                exception.discard();
                Ok(None)
            } else {
                Err(crate::ExecError::Raised { exception })
            }
        }
        Err(error) => Err(error),
    }
}

fn exception_is(instance: &Instance, exception: NonNull<Header>, name: &str) -> bool {
    instance.type_named(name).is_some_and(|base| {
        instance.is_subtype(instance.type_of(exception), base)
    })
}

/// 填 `fget`／`fset`／`fdel`，并按 CPython `property_init` 算 `__doc__` 与 `getter_doc`。
fn property_initialize(
    instance: &Instance,
    target: NonNull<Header>,
    fget: NonNull<Header>,
    fset: NonNull<Header>,
    fdel: NonNull<Header>,
    doc_arg: Option<NonNull<Header>>,
) -> Result<(), crate::ExecError> {
    let none = instance.singletons().none();
    let mut stored_doc: Option<NonNull<Header>> = None;
    let mut getter_doc = false;
    if let Some(doc) = doc_arg {
        if doc != none {
            instance.retain(doc);
            stored_doc = Some(doc);
        }
    }
    if stored_doc.is_none() && fget != none {
        match attribute_get_full(instance, fget, "__doc__") {
            Ok(Some(value)) => {
                if value != none {
                    stored_doc = Some(value);
                    getter_doc = true;
                } else {
                    // SAFETY: value 是 attribute_optional_of 给的新引用。
                    unsafe { instance.release_object(value.as_ptr()) };
                }
            }
            Ok(None) => {}
            Err(crate::ExecError::Raised { exception }) => {
                if exception_is(instance, exception.get(), "AttributeError") {
                    exception.discard();
                } else {
                    return Err(crate::ExecError::Raised { exception });
                }
            }
            Err(error) => return Err(error),
        }
    }
    let (old_fget, old_fset, old_fdel, old_name);
    {
        // SAFETY: 调用方已确认 target 是 property 布局的存活对象。
        let object = unsafe { &mut *target.as_ptr().cast::<PropertyObject>() };
        old_fget = object.fget();
        old_fset = object.fset();
        old_fdel = object.fdel();
        old_name = object.set_name(None);
        instance.retain(fget);
        instance.retain(fset);
        instance.retain(fdel);
        object.set_fget(fget);
        object.set_fset(fset);
        object.set_fdel(fdel);
        object.set_getter_doc(getter_doc);
    }
    // SAFETY: 被顶下来的引用由本函数消费。
    unsafe { instance.release_object(old_fget.as_ptr()) };
    // SAFETY: 同上。
    unsafe { instance.release_object(old_fset.as_ptr()) };
    // SAFETY: 同上。
    unsafe { instance.release_object(old_fdel.as_ptr()) };
    if let Some(old_name) = old_name {
        // SAFETY: 同上。
        unsafe { instance.release_object(old_name.as_ptr()) };
    }
    let doc_value = match stored_doc {
        Some(doc) => doc,
        None => instance.retain(none),
    };
    let result = crate::executor::protocol::instance_attribute_set(
        instance,
        target,
        "__doc__",
        doc_value,
        0,
    );
    if let Err(error) = result {
        // 子类的 `__doc__` 写不进去（`__slots__` 无对应槽）⇒ 非 getter 来源的 doc 静默丢弃；
        // getter 来自 `fget.__doc__` 时照参考实现抛 AttributeError。
        if !instance
            .hot_type(HotId::Property)
            .is_some_and(|base| instance.type_of(target) == base)
            && !getter_doc
        {
            if let crate::ExecError::Raised { exception } = error {
                if exception_is(instance, exception.get(), "AttributeError") {
                    exception.discard();
                    return Ok(());
                }
                return Err(crate::ExecError::Raised { exception });
            }
            return Err(error);
        }
        return Err(error);
    }
    Ok(())
}

fn property_is_property(instance: &Instance, target: NonNull<Header>) -> bool {
    instance
        .hot_type(HotId::Property)
        .is_some_and(|base| instance.is_subtype(instance.type_of(target), base))
}

fn property_layout_ok(instance: &Instance, target: NonNull<Header>) -> bool {
    crate::builtin_objects::builtin_wrapper_layout_ok(
        instance,
        target,
        "property",
        core::mem::size_of::<PropertyObject>(),
    )
}

fn property_raw_attr(
    instance: &Instance,
    property: NonNull<Header>,
    name: &str,
) -> Option<NonNull<Header>> {
    let mapping = instance.instance_attributes_of(property)?;
    instance.dict_get(mapping, name)
}

fn property_stored_name(
    instance: &Instance,
    property: NonNull<Header>,
) -> Option<NonNull<Header>> {
    if let Some(value) = property_raw_attr(instance, property, "__name__") {
        return Some(value);
    }
    // SAFETY: property 是 property 布局的存活对象。
    let object = unsafe { &*property.as_ptr().cast::<PropertyObject>() };
    object.name()
}

fn property_stored_doc(instance: &Instance, property: NonNull<Header>) -> Option<NonNull<Header>> {
    property_raw_attr(instance, property, "__doc__")
}

fn property_effective_name(
    instance: &Instance,
    property: NonNull<Header>,
) -> Result<Option<NonNull<Header>>, crate::ExecError> {
    if let Some(value) = property_stored_name(instance, property) {
        instance.retain(value);
        return Ok(Some(value));
    }
    let none = instance.singletons().none();
    // SAFETY: property 是 property 布局的存活对象。
    let fget = unsafe { &*property.as_ptr().cast::<PropertyObject>() }.fget();
    if fget == none {
        return Ok(None);
    }
    match attribute_get_full(instance, fget, "__name__") {
        Ok(Some(value)) => Ok(Some(value)),
        Ok(None) => Ok(None),
        Err(crate::ExecError::Raised { exception }) => {
            if exception_is(instance, exception.get(), "AttributeError") {
                exception.discard();
                Ok(None)
            } else {
                Err(crate::ExecError::Raised { exception })
            }
        }
        Err(error) => Err(error),
    }
}

/// `p.getter(f)`／`p.setter(f)`／`p.deleter(f)` 的**共用实现** ✓（返回新 property ✓）。
pub(crate) unsafe fn property_bind_native(
    slot: PropertySlot,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    instance: &Instance,
) -> Result<NonNull<Header>, crate::ExecError> {
    let owner = bound_property(instance, bound)?;
    if !property_is_property(instance, owner) {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "property method needs a property",
        ));
    }
    if !property_layout_ok(instance, owner) {
        return Err(crate::builtin_objects::wrapper_layout_unsupported(
            instance, owner, "property",
        ));
    }
    let method = match slot {
        PropertySlot::Getter => "getter",
        PropertySlot::Setter => "setter",
        PropertySlot::Deleter => "deleter",
    };
    if args.len() != 1 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "property.{method}() takes exactly one argument ({} given)",
                args.len()
            ),
        ));
    }
    let none = instance.singletons().none();
    let provided = args[0];
    let (old_fget, old_fset, old_fdel, old_getter_doc, exact) = {
        // SAFETY: owner 已核对为 property 布局的存活对象。
        let object = unsafe { &*owner.as_ptr().cast::<PropertyObject>() };
        (
            object.fget(),
            object.fset(),
            object.fdel(),
            object.getter_doc(),
            instance
                .hot_type(HotId::Property)
                .is_some_and(|base| instance.type_of(owner) == base),
        )
    };
    let (new_fget, new_fset, new_fdel) = match slot {
        PropertySlot::Getter => (
            if provided == none { old_fget } else { provided },
            old_fset,
            old_fdel,
        ),
        PropertySlot::Setter => (
            old_fget,
            if provided == none { old_fset } else { provided },
            old_fdel,
        ),
        PropertySlot::Deleter => (
            old_fget,
            old_fset,
            if provided == none { old_fdel } else { provided },
        ),
    };
    // CPython property_copy：`getter_doc` 且新 getter 非 None ⇒ 交给新 getter 的 doc；
    // 否则基类带旧 `prop_doc`，子类传 None（子类的 doc 在实例字典／槽里，不参与拷贝）。
    let doc_arg = if old_getter_doc && new_fget != none {
        none
    } else if exact {
        property_stored_doc(instance, owner).unwrap_or(none)
    } else {
        none
    };
    let constructed = crate::executor::call::call_value(
        instance,
        instance.type_of(owner).cast::<Header>(),
        &[new_fget, new_fset, new_fdel, doc_arg],
        &[],
    )?;
    if property_is_property(instance, constructed) && property_layout_ok(instance, constructed) {
        if let Some(name) = property_stored_name(instance, owner) {
            instance.retain(name);
            // SAFETY: 刚核对 constructed 是 property 布局的存活对象。
            let object = unsafe { &*constructed.as_ptr().cast::<PropertyObject>() };
            if let Some(old_name) = object.set_name(Some(name)) {
                // SAFETY: 旧名字那份引用由本函数消费。
                unsafe { instance.release_object(old_name.as_ptr()) };
            }
        }
    }
    Ok(constructed)
}

/// 描述符错误文案前缀：`property '<名字>' of '<类型>' object`。
pub(crate) fn property_display(
    instance: &Instance,
    property: NonNull<Header>,
    receiver: NonNull<Header>,
) -> Result<String, crate::ExecError> {
    // SAFETY: receiver 是本次调用借来的存活对象。
    let object_type = unsafe { receiver.as_ref() }.ty();
    let qualname = instance.type_qualname_value(object_type.cast::<Header>());
    let name = property_effective_name(instance, property)?;
    let rendered = match name {
        Some(name) => {
            let text = instance.object_repr(name);
            // SAFETY: name 是本函数持有的新引用。
            unsafe { instance.release_object(name.as_ptr()) };
            Some(text?)
        }
        None => None,
    };
    Ok(match rendered {
        Some(text) => format!("property {text} of '{qualname}' object"),
        None => format!("property of '{qualname}' object"),
    })
}

/// `property.__name__` 的 getset 描述符 getter：显式名字优先，否则回退 `fget.__name__`。
pub(crate) fn property_name_get(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(target) = args.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__name__' of 'property' object needs an argument",
        ));
    };
    if !property_is_property(instance, target) {
        let name = instance.type_name(instance.type_of(target));
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("descriptor '__name__' for 'property' objects doesn't apply to a '{name}' object"),
        ));
    }
    if !property_layout_ok(instance, target) {
        return Err(crate::builtin_objects::wrapper_layout_unsupported(
            instance, target, "property",
        ));
    }
    match property_effective_name(instance, target)? {
        Some(value) => Ok(value),
        None => Err(instance.raise_builtin_error(
            "AttributeError",
            "'property' object has no attribute '__name__'",
        )),
    }
}

/// `property.__set_name__(owner, name)`：把名字存到 property 自身的 `prop_name` 字段。
pub(crate) fn property_set_name_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let (target, rest) = match bound {
        Some(target) => (target, args),
        None => {
            let Some((target, rest)) = args.split_first() else {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "__set_name__() missing self",
                ));
            };
            (*target, rest)
        }
    };
    if !property_is_property(instance, target) {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__set_name__' for 'property' objects doesn't apply to this object",
        ));
    }
    if !property_layout_ok(instance, target) {
        return Err(crate::builtin_objects::wrapper_layout_unsupported(
            instance, target, "property",
        ));
    }
    if rest.len() != 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "__set_name__() takes 2 positional arguments but {} were given",
                rest.len()
            ),
        ));
    }
    let name = rest[1];
    instance.retain(name);
    // SAFETY: 上面已核对 target 是 property 布局的存活对象。
    let object = unsafe { &*target.as_ptr().cast::<PropertyObject>() };
    if let Some(old_name) = object.set_name(Some(name)) {
        // SAFETY: 旧名字那份引用由本函数消费。
        unsafe { instance.release_object(old_name.as_ptr()) };
    }
    Ok(instance.retain(instance.singletons().none()))
}
