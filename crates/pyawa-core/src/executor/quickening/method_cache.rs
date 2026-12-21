// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 方法内联缓存（`AttrInline kind=5`）的实例字典守卫。
//!
//! 方法 IC 只存类型（元类外的类型 MRO）里的函数指针；它**不能**绕过实例字典：
//! `obj.method` 在实例上被赋值遮蔽时，命中旧缓存就会调错函数（`configparser` 的
//! `cf.optionxform = lambda x: x` 是典型）。这里按「实例字典地址 ＋ 结构版本」守卫，
//! 属性一写版本就前进 ⇒ 立即失效；无实例字典时存 `(0, 0)`。

use crate::{Header, HotId, Instance};
use core::ptr::NonNull;

/// 方法 IC（`kind=5`）的实例字典状态：无实例字典 ⇒ `(0,0)`；精确 dict ⇒ `(地址, 版本)`；
/// 自定义映射 ⇒ `None`（不缓存，避免旁路）。
pub(crate) fn method_ic_mapping_state(
    instance: &Instance,
    object: NonNull<Header>,
) -> Option<(usize, u64)> {
    match crate::executor::protocol::instance_attributes(instance, object) {
        None => Some((0, 0)),
        Some(mapping) => {
            if !instance.hot_type_is(HotId::Dict, instance.type_of(mapping)) {
                return None;
            }
            let dict = unsafe { &*mapping.as_ptr().cast::<crate::DictObject>() };
            Some((mapping.as_ptr() as usize, dict.version()))
        }
    }
}

/// 实例上是否有同名属性（会遮蔽类型字典里的方法）。自定义映射一律当作"可能有"。
pub(crate) fn method_ic_has_instance_attr(
    instance: &Instance,
    object: NonNull<Header>,
    name: &str,
) -> bool {
    match crate::executor::protocol::instance_attributes(instance, object) {
        None => false,
        Some(mapping) => {
            if !instance.hot_type_is(HotId::Dict, instance.type_of(mapping)) {
                return true;
            }
            instance.dict_get(mapping, name).is_some()
        }
    }
}

/// 方法 IC 命中检查：类型地址／类型版本 + 实例字典地址／版本都对上才可命中。
pub(crate) fn method_ic_matches(
    instance: &Instance,
    object: NonNull<Header>,
    ic: &crate::code::AttrInline,
) -> bool {
    if ic.kind != 5 || instance.is_type_object(object) {
        return false;
    }
    if ic.type_address != instance.type_of(object).as_ptr() as usize
        || ic.type_version != instance.type_version()
    {
        return false;
    }
    match method_ic_mapping_state(instance, object) {
        Some((mapping_address, keys_version)) => {
            mapping_address == ic.mapping_address && keys_version == ic.keys_version
        }
        None => false,
    }
}
