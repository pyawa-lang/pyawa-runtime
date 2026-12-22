// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
/// 一个单元及其**所有嵌套 code 常量**里**按名字读取**的 `co_names`（`LOAD_GLOBAL`／
/// `LOAD_NAME`／`LOAD_FROM_DICT_OR_GLOBALS`，含自身 ✓）—— 用来发现方法体里引用的外层名字
/// 与类型参数。**不能收全部 `co_names`**：属性名（`LOAD_ATTR`）也在 `co_names` 里，误收会把
/// 外层同名局部变成 cell，进而让方法里的同名参数／局部错绑到外层（实测 `self.value = value`
/// 在 `value` 为外层局部时写成外层值）。
pub(crate) fn nested_unit_names(unit: &CompiledUnit) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    collect_nested_unit_names(unit, &mut out);
    out
}

pub(crate) fn collect_nested_unit_names(unit: &CompiledUnit, out: &mut Vec<String>) {
    for name in global_load_names(unit) {
        if !out.iter().any(|item| item == &name) {
            out.push(name);
        }
    }
    for constant in &unit.constants {
        if let Constant::Code(inner) = constant {
            collect_nested_unit_names(inner, out);
        }
    }
}

