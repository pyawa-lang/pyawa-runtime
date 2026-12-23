// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 作用域限定的编译期语法检查（`yield outside function`／`import *` 的模块限定）。

use super::*;

/// 本作用域（不下探嵌套函数／类体）里有 `from … import *` 吗？
pub(crate) fn statements_have_star_import(statements: &[Statement]) -> bool {
    statements.iter().any(|statement| match statement {
        Statement::ImportFrom { star: true, .. } => true,
        Statement::If { then_body, else_body, .. } => {
            statements_have_star_import(then_body) || statements_have_star_import(else_body)
        }
        Statement::While { body, else_body, .. } | Statement::For { body, else_body, .. } => {
            statements_have_star_import(body) || statements_have_star_import(else_body)
        }
        Statement::Try { body, handlers, else_body, finally_body, .. } => {
            statements_have_star_import(body)
                || handlers.iter().any(|handler| statements_have_star_import(&handler.body))
                || statements_have_star_import(else_body)
                || statements_have_star_import(finally_body)
        }
        Statement::With { body, .. } => statements_have_star_import(body),
        Statement::Match { cases, .. } => {
            cases.iter().any(|case| statements_have_star_import(&case.body))
        }
        _ => false,
    })
}
