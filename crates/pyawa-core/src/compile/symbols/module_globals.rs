// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 模块层显式全局名的收集（round 44；从 `bindings.rs` 拆出，保持单文件 ≤800 行）。

use super::*;

/// **模块层的显式全局名**（round 44）：模块里**任意嵌套作用域**的 `global` 声明都会让
/// 模块层的同名读写走 `GLOBAL` 变体（`x=0; def f(): global x` ⇒ 模块的 `x=0` 是
/// `STORE_GLOBAL`，`y=x` 是 `LOAD_GLOBAL`）。在 `exec(code, globals, locals)` 的
/// 分离命名空间里有语义差别：模块层的 `STORE_NAME` 写 locals、`STORE_GLOBAL` 写 globals
/// （`test_scope.testGlobalInParallelNestedFunctions`／`testScopeOfGlobalStmt`）。
pub(crate) fn collect_module_globals(statements: &[Statement], out: &mut Vec<String>) {
    for statement in statements {
        match statement {
            Statement::Global(names, _) => {
                for name in names {
                    if !out.iter().any(|item| item == name) {
                        out.push(name.clone());
                    }
                }
            }
            Statement::Def { body, .. } | Statement::Class { body, .. } => {
                collect_module_globals(body, out);
            }
            Statement::If {
                then_body,
                else_body,
                ..
            } => {
                collect_module_globals(then_body, out);
                collect_module_globals(else_body, out);
            }
            Statement::While { body, else_body, .. }
            | Statement::For { body, else_body, .. } => {
                collect_module_globals(body, out);
                collect_module_globals(else_body, out);
            }
            Statement::Try {
                body,
                handlers,
                else_body,
                finally_body,
                ..
            } => {
                collect_module_globals(body, out);
                for handler in handlers {
                    collect_module_globals(&handler.body, out);
                }
                collect_module_globals(else_body, out);
                collect_module_globals(finally_body, out);
            }
            Statement::With { body, .. } => collect_module_globals(body, out),
            _ => {}
        }
    }
}
