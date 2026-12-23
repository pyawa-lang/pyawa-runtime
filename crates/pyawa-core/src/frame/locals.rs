// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 帧的 `locals`／`f_locals` 快照（round 44 从 `methods.rs` 拆出，保持单文件 ≤800 行）。

use super::*;

impl Frame {
    pub fn locals_snapshot(&self, instance: &Instance) -> NonNull<Header> {
        // **模块／类帧** ✓：`f_locals` **就是那个命名空间** ✓（实测参照在模块级给 10 项 ⇒ 不是空表 ✓）。
        // 类帧同时带 `globals` 与 `namespace`，但它的 locals 仍是 class 命名空间（不是函数快照）✓。
        if let Some(namespace) = self.namespace() {
            // SAFETY: 命名空间由帧持有 ✓，这里新增一份引用交给调用方 ✓。
            unsafe { instance.incref_object(namespace.as_ptr()) };
            return namespace;
        }
        let dict = instance.new_dict();
        let Some(code_header) = self.code() else {
            return dict;
        };
        // SAFETY: code 由帧持有，存活。
        let code = unsafe { &*code_header.as_ptr().cast::<crate::CodeObject>() };
        // **localsplus 全表**（round 83）：除了 `co_varnames` 还要收 **cell/free 槽** ✓
        // —— 参照的 `f_locals` 快照含闭包槽（`test_frame.test_closure_with_inline_comprehension`
        // 的 `KeyError: 'k'` 就是漏了 cellvar ✓）。**cell/free 槽要解引用**（round 44）：
        // 先前的 `local(slot)` 直接交 cell 对象 ⇒ `locals()`／隐式 `eval()` 命名空间里是 cell，
        // 用户代码对名字做 `x + 1` 会报 `unsupported operand type(s) for +: 'cell' and 'int'` ✗
        //（`test_scope.testLocalsFunction`／`testEvalFreeVars`）。
        for slot in 0..self.kinds().len() {
            let value = match self.slot_kind(slot) {
                crate::code::SlotKind::Cell | crate::code::SlotKind::Free => {
                    let Ok(Some(entry)) = self.cell(slot) else {
                        continue;
                    };
                    // **内联推导式暂存目标时会把这个 cell 槽的 cell 换成一个裸值**
                    //（`LOAD_FAST_AND_CLEAR`／`STORE_FAST` 的既有实现；CPython 的槽模型里
                    //  cell 槽也可被 `STORE_FAST` 直接写值）。`locals()` 在推导式体里必须
                    // 看得见这个裸值（`test_frame.test_closure_with_inline_comprehension`），
                    // 不能把它当 `CellObject` 去 `value()`（否则 panic：RefCell 借用错位）。
                    let is_cell = instance.hot_type(HotId::Cell).is_some_and(|cell_type| {
                        instance.is_subtype(instance.type_of(entry), cell_type)
                    });
                    if is_cell {
                        // SAFETY: 类型已确认是 cell，对象由帧持有，存活；`value()` 只借用。
                        let object = unsafe { &*entry.as_ptr().cast::<crate::cell::CellObject>() };
                        match object.value() {
                            Some(value) => value,
                            None => continue,
                        }
                    } else {
                        entry
                    }
                }
                crate::code::SlotKind::Local => match self.local(slot) {
                    Ok(Some(value)) => value,
                    _ => continue,
                },
            };
            let name = crate::executor::format::localsplus_name(code, slot);
            instance.dict_set(dict, &name, value);
        }
        dict
    }
}
