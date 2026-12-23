// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 内建类型的方法面，**按类型族分文件** ✓（第 123 轮起 ✓）：先从 `builtin_objects.rs` 搬 `str` 族 ✓。
//!
//! 取舍 ✓：**派发表**（`str_method_native` 一类）留在 `builtin_objects.rs` ✓ —— 它们是族之间的粘合层 ✓。

pub(crate) mod str;
pub(crate) mod compile;
pub(crate) mod compile_checks;
pub(crate) mod source_encoding;
pub(crate) mod bytes;
pub(crate) mod dict;
pub(crate) mod dict_views;
pub(crate) mod defaultdict;
pub(crate) mod deque;
pub(crate) mod list;
pub(crate) mod namespace;
pub(crate) mod object;
pub(crate) mod object_exception;
pub(crate) mod object_getstate;
pub(crate) mod object_reduce;
pub mod context;
pub(crate) mod generator;
pub(crate) mod set;
pub(crate) mod property;
pub(crate) mod property_meta;
pub(crate) mod int;
pub(crate) mod int_input;
pub(crate) mod int_from_bytes;
pub(crate) mod function;
pub(crate) mod float;
pub(crate) mod float_methods;
pub(crate) mod thread;
pub(crate) mod typing;
