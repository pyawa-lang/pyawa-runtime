// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

/// **内建 `enumerate`**：惰性推进内层迭代器并配上当前下标（下标是 Python int，支持任意精度）。
pub(crate) fn advance_enumerate(
    instance: &Instance,
    iterator: NonNull<Header>,
    opcode: u8,
    depth: usize,
) -> Result<Option<NonNull<Header>>, ExecError> {
    // SAFETY: 类型身份已确认，载荷是 ItStateObject。
    let state = unsafe { &*iterator.as_ptr().cast::<crate::builtin_objects::ItStateObject>() };
    let crate::builtin_objects::ItStateKind::Enumerate { inner, index } = state.kind() else {
        return Err(ExecError::Unsupported {
            opcode,
            what: "enumerate 的状态不对",
        });
    };
    let Some(value) = advance_iterator_at(instance, inner, opcode, depth + 1)? else {
        return Ok(None);
    };
    let pair = instance.new_tuple(vec![instance.retain(index), value]);
    let Some(number) = instance.int_of(index) else {
        instance.release(pair);
        return Err(instance.raise_builtin_error("TypeError", "enumerate 的下标不是整数"));
    };
    let next_index = instance.new_int_value(crate::bigint::IntValue::from_big(
        number
            .to_bigint()
            .add(&crate::bigint::BigInt::from_i64(1)),
    ));
    state.set_kind(crate::builtin_objects::ItStateKind::Enumerate {
        inner,
        index: next_index,
    });
    instance.release(index);
    Ok(Some(pair))
}
