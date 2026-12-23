// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 属性协议辅助（round 42）：带 `__getattr__` 回退的可选读取。
use super::*;

/// **带 `__getattr__` 回退的可选属性读取**（round 42）：返回**新引用**；找不到（包括
/// `__getattr__` 抛 `AttributeError`）给 `None`，其它异常原样上抛。给 `yield from` 的
/// `send`／`throw`／`close` 探测与 `property` 的 doc/name 回退共用。
pub(crate) fn attribute_optional_protocol(
    instance: &Instance,
    object: NonNull<Header>,
    name: &str,
) -> Result<Option<NonNull<Header>>, ExecError> {
    match attribute_lookup_with_getattr(instance, object, name) {
        Ok(Attribute::Owned(value)) => Ok(Some(value)),
        Ok(Attribute::Value(value)) => {
            instance.retain(value);
            Ok(Some(value))
        }
        Ok(Attribute::Method { function, this }) => {
            instance.retain(function);
            instance.retain(this);
            let method = instance.alloc(MethodObject::new(
                instance.hot_type(HotId::Method).expect("method 已登记"),
                function,
                this,
            ));
            Ok(Some(method.into_raw().cast::<Header>()))
        }
        Err(ExecError::Raised { exception }) => {
            // SAFETY: exception 是存活对象。
            let ty = unsafe { exception.get().as_ref() }.ty();
            if instance
                .hot_type(HotId::AttributeError)
                .is_some_and(|base| instance.is_subtype(ty, base))
            {
                exception.discard();
                Ok(None)
            } else {
                Err(ExecError::Raised { exception })
            }
        }
        Err(error) => Err(error),
    }
}

