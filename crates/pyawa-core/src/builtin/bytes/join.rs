// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `bytes.join(iterable)`：通过迭代器协议接受任意可迭代对象。

use super::*;

/// `bytes.join(iterable)`：把一串 `bytes` 用自己接起来。
pub(crate) fn bytes_join_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let separator = bytes_receiver(instance, bound)?;
    let Some(iterable) = args.first() else {
        return Err(crate::ExecError::Unsupported {
            opcode: 0,
            what: "bytes.join 少给了实参",
        });
    };
    let iterator = match instance.iter_object(*iterable) {
        Ok(iterator) => iterator,
        Err(error) => {
            crate::executor::runtime::discard_error(instance, &error);
            return Err(instance.raise_builtin_error(
                "TypeError",
                "can only join an iterable",
            ));
        }
    };
    let mut out: Vec<u8> = Vec::new();
    let mut index = 0usize;
    let mut first = true;
    loop {
        let next = instance.advance_iterator(iterator);
        let item = match next {
            Ok(Some(item)) => item,
            Ok(None) => break,
            Err(error) => {
                // SAFETY: iterator 的这份引用由本函数持有。
                unsafe { instance.release_object(iterator.as_ptr()) };
                return Err(error);
            }
        };
        let Some(value) = instance.bytes_value(item) else {
            let name = instance.type_name(instance.type_of(item));
            // item 是新引用；报错前把 item 与 iterator 一起还掉。
            unsafe { instance.release_object(item.as_ptr()) };
            unsafe { instance.release_object(iterator.as_ptr()) };
            // 实测：`b','.join([1])` ⇒ `sequence item 0: expected a bytes-like object, int found`
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("sequence item {index}: expected a bytes-like object, {name} found"),
            ));
        };
        if !first {
            out.extend_from_slice(&separator);
        }
        out.extend_from_slice(value);
        first = false;
        index += 1;
        // SAFETY: item 是新引用，已取完值。
        unsafe { instance.release_object(item.as_ptr()) };
    }
    // SAFETY: iterator 的这份引用由本函数持有。
    unsafe { instance.release_object(iterator.as_ptr()) };
    Ok(instance.new_bytes(&out))
}
