// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! frozenset 元素的**内部键哈希**（与 `hash()` 内建面使用同一套
//! `_collections_abc.Set._hash` 口径；元素哈希走 `key_hash_checked_at`）。

use crate::executor::ExecError;
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

/// 见模块文档。返回 `None` 表示某个元素不可哈希（调用方按不可哈希处理）。
pub(crate) fn frozenset_hash(
    instance: &Instance,
    object: NonNull<Header>,
    depth: usize,
) -> Result<Option<u64>, ExecError> {
    let items = instance.set_items(object).unwrap_or_default();
    let mut hash = 1_927_868_237u64.wrapping_mul((items.len() as u64) + 1);
    for item in items {
        let Some(element_hash) =
            crate::executor::values::key_hash_checked_at(instance, item, depth + 1)?
        else {
            return Ok(None);
        };
        let mixed = (element_hash ^ (element_hash << 16) ^ 89_869_747).wrapping_mul(3_644_798_167);
        hash ^= mixed;
    }
    hash ^= (hash >> 11) ^ (hash >> 25);
    hash = hash.wrapping_mul(69_069).wrapping_add(907_133_923);
    let signed = hash as i64;
    Ok(Some(if signed == -1 { 590_923_713 } else { signed } as u64))
}
