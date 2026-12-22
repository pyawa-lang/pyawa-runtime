// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `compile` 的子模块：源码解析（拆分自单文件时期；按域拆成 `parser/` 目录）。
//!
//! 入口 [`parse_module`]；语句／表达式／类型／目标／模式各域在同一目录。

use super::*;

mod statements;
mod expressions;
mod atoms;
mod fstrings;
mod lambdas;
mod types;
mod targets;
mod patterns;

pub(crate) use self::statements::*;
pub(crate) use self::expressions::*;
pub(crate) use self::atoms::*;
pub(crate) use self::fstrings::*;
pub(crate) use self::lambdas::*;
pub(crate) use self::types::*;
pub(crate) use self::targets::*;
pub(crate) use self::patterns::*;

/// 形参表的共同校验（`def`／`lambda` 共用）：默认值次序、重复名、非法名、裸 `*`。
pub(crate) fn validate_parameters(
    parameters: &[Parameter],
    kwonly: &[Parameter],
    varargs: Option<&str>,
    varkw: Option<&str>,
    bare_star: bool,
) -> Result<(), CompileError> {
    if bare_star && kwonly.is_empty() {
        return Err(CompileError::Syntax(
            "named arguments must follow bare *".to_owned(),
        ));
    }
    // **仅位置／位置参数**受"C 默认值在前"规则约束；**仅关键字**参数允许
    // 默认值后面跟无默认值（`def f(*, a=1, b)` 合法，PEP 3102）。
    let mut seen_default = false;
    for parameter in parameters {
        if parameter.default.is_some() {
            seen_default = true;
        } else if seen_default {
            return Err(CompileError::Syntax(
                "parameter without a default follows parameter with a default".to_owned(),
            ));
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    let mut all_names: Vec<&str> = parameters.iter().map(|item| item.name.as_str()).collect();
    all_names.extend(kwonly.iter().map(|item| item.name.as_str()));
    if let Some(name) = varargs {
        all_names.push(name);
    }
    if let Some(name) = varkw {
        all_names.push(name);
    }
    for name in all_names {
        if matches!(name, "None" | "True" | "False") {
            return Err(CompileError::Syntax("invalid syntax".to_owned()));
        }
        if seen.contains(&name) {
            return Err(CompileError::Syntax(format!(
                "duplicate argument '{name}' in function definition"
            )));
        }
        seen.push(name);
    }
    Ok(())
}

/// **硬关键字表**（CPython 3.14 的 `keyword.kwlist`；**不含**软关键字 `_`/`case`/`match`/`type` ✓）。
///
/// 词法器只把其中一部分给了独立 `Lexeme` 变体（`if`/`while`/…）；其余（`and`/`or`/`not`/`is`/
/// `as`/`elif`/`except`/`finally`/`lambda`/`True`/`False`/`None`）以 `Lexeme::Name` 形态流进
/// 解析器（**运算符/字面量位置**先被上层吃掉 ✓）。先前**名字位置**不查 ⇒ `exec("and = 42")`
/// 被当成合法赋值 ✗（`test_keyword.test_all_keywords_fail_to_be_used_as_names` 一条钉住 ✓）。
pub(crate) fn is_hard_keyword(name: &str) -> bool {
    matches!(
        name,
        "False" | "None" | "True" | "and" | "as" | "assert" | "async" | "await" | "break"
            | "class" | "continue" | "def" | "del" | "elif" | "else" | "except" | "finally"
            | "for" | "from" | "global" | "if" | "import" | "in" | "is" | "lambda" | "nonlocal"
            | "not" | "or" | "pass" | "raise" | "return" | "try" | "while" | "with" | "yield"
    )
}
