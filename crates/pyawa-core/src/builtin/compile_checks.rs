// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `compile()` 的源码诊断（round 43）：`PyCF_ALLOW_INCOMPLETE_INPUT` 的不完整输入判定、
//! 以及 CPython 的 `SyntaxWarning`（非法转义 / `"is"` 与字面量比较）。
//!
//! 只做词法级判断（`python_tokens`），不复制编译器语法；具体报错与位置仍由编译器的错误文本
//! 给出。本模块的判定是**面向 `codeop` 的兼容启发式**：先看词法上尚未闭合的结构，再看
//! 编译器的错误文本。

use core::ptr::NonNull;

use crate::builtin::compile::syntax_error_at;
use crate::executor::{attribute_optional_protocol, ExecError};
use crate::header::Header;
use crate::instance::Instance;
use crate::{PythonToken, PythonTokenKind};

/// 一条待发的 `SyntaxWarning`。
struct PendingWarning {
    message: String,
    line: u32,
}

/// 把 `(行, 列)`（行 1 基、列 0 基，列按字符）换成源码字节偏移。
fn byte_offset_of(source: &str, line: u32, column: u32) -> Option<usize> {
    if line == 0 {
        return None;
    }
    let mut current = 1u32;
    let mut line_start = 0usize;
    if line > 1 {
        let mut found = false;
        for (index, character) in source.char_indices() {
            if character == '\n' {
                current += 1;
                if current == line {
                    line_start = index + 1;
                    found = true;
                    break;
                }
            }
        }
        if !found {
            return None;
        }
    }
    let line_end = source[line_start..]
        .find('\n')
        .map(|offset| line_start + offset)
        .unwrap_or(source.len());
    let segment = &source[line_start..line_end];
    let mut chars = 0u32;
    for (offset, _) in segment.char_indices() {
        if chars == column {
            return Some(line_start + offset);
        }
        chars += 1;
    }
    if chars == column {
        Some(line_end)
    } else {
        None
    }
}

/// token 覆盖的源码原文。
fn token_text<'a>(source: &'a str, token: &PythonToken) -> Option<&'a str> {
    let start = byte_offset_of(source, token.start.0, token.start.1)?;
    let end = byte_offset_of(source, token.end.0, token.end.1)?;
    if start <= end && end <= source.len() {
        source.get(start..end)
    } else {
        None
    }
}

fn significant(kind: PythonTokenKind) -> bool {
    !matches!(
        kind,
        PythonTokenKind::Newline
            | PythonTokenKind::Indent
            | PythonTokenKind::Dedent
            | PythonTokenKind::End
    )
}

fn previous_significant(tokens: &[PythonToken], index: usize) -> Option<usize> {
    (0..index).rev().find(|&position| significant(tokens[position].kind))
}

fn next_significant(tokens: &[PythonToken], index: usize) -> Option<usize> {
    (index..tokens.len()).find(|&position| significant(tokens[position].kind))
}

/// 源码是否只有空白／注释（`codeop` 的预处理用同一判定）。
pub(crate) fn source_is_blank_or_comments(source: &str) -> bool {
    source.lines().all(|line| {
        let trimmed = line.trim();
        trimmed.is_empty() || trimmed.starts_with('#')
    })
}

/// 源码最后一个非空行的代码部分是否以 `:` 收尾（体待缩进）。
fn source_trimmed_ends_with_colon(source: &str) -> bool {
    for line in source.lines().rev() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let code_part = trimmed.split('#').next().unwrap_or(trimmed).trim_end();
        return code_part.ends_with(':');
    }
    false
}

/// 源码的第一个有效 token 是不是复合语句（`if`／`def`／`class`／`@` …）。
pub(crate) fn source_starts_compound(source: &str) -> bool {
    let Ok(tokens) = crate::python_tokens(source) else {
        return false;
    };
    for token in &tokens {
        if !significant(token.kind) {
            continue;
        }
        let Some(text) = token_text(source, token) else {
            return false;
        };
        if token.kind == PythonTokenKind::Op {
            return text == "@";
        }
        if token.kind == PythonTokenKind::Name {
            return matches!(
                text,
                "if" | "for" | "while" | "def" | "class" | "try" | "with" | "async" | "match"
            );
        }
        return false;
    }
    false
}

/// 词法上是否有尚未闭合的 `(`／`[`／`{`（失配的闭括号算非法而非不完整）。
fn source_has_unclosed_bracket(source: &str) -> bool {
    let Ok(tokens) = crate::python_tokens(source) else {
        return false;
    };
    let mut stack: Vec<char> = Vec::new();
    for token in &tokens {
        if token.kind != PythonTokenKind::Op {
            continue;
        }
        let Some(text) = token_text(source, token) else {
            return false;
        };
        for character in text.chars() {
            match character {
                '(' | '[' | '{' => stack.push(character),
                ')' => {
                    if stack.pop() != Some('(') {
                        return false;
                    }
                }
                ']' => {
                    if stack.pop() != Some('[') {
                        return false;
                    }
                }
                '}' => {
                    if stack.pop() != Some('{') {
                        return false;
                    }
                }
                _ => {}
            }
        }
    }
    !stack.is_empty()
}

/// 源码是否留下一个未闭合的三引号串（粗判；只用于错误文本是"没有收尾引号"时的分类）。
fn source_has_unclosed_triple_quote(source: &str) -> bool {
    for delimiter in ["'''", "\"\"\""] {
        if source.matches(delimiter).count() % 2 == 1 {
            return true;
        }
    }
    false
}

fn source_ends_with_line_continuation(source: &str) -> bool {
    source.ends_with("\\\n") || source.ends_with("\\\r\n") || source.ends_with('\\')
}

/// `compile()` 成功但源码按 `PyCF_ALLOW_INCOMPLETE_INPUT` 仍应算不完整的情形：
/// `single` 模式的空源码／无末尾换行的复合语句，以及 `eval` 模式的空源码。
///
/// **只在 DONT_IMPLY_DEDENT＋ALLOW_INCOMPLETE 同时给时由调用方启用**（`codeop` 的常态）；
/// `exec` 模式的空源码是合法的（返回空模块 code）。
pub(crate) fn successfully_compiled_source_is_incomplete(source: &str, mode: &str) -> bool {
    if matches!(mode, "single" | "eval") && source_is_blank_or_comments(source) {
        return true;
    }
    mode == "single" && !source.ends_with('\n') && source_starts_compound(source)
}

/// 编译失败时，错误文本是否表示"输入还没完"（可继续补充成合法源码）。
pub(crate) fn compile_error_indicates_incomplete(message: &str, source: &str) -> bool {
    if message.contains("Some(End)") {
        return true;
    }
    if source_has_unclosed_bracket(source) {
        return true;
    }
    if message.contains("体要缩进") {
        return source_trimmed_ends_with_colon(source);
    }
    if message.contains("少了 `)`") {
        return true;
    }
    if message.contains("字符串没有收尾引号") {
        return source_has_unclosed_triple_quote(source)
            || source_ends_with_line_continuation(source)
            || !source.ends_with('\n');
    }
    if message.contains("反斜杠后面没有字符") {
        return source.ends_with('\\');
    }
    // eval 模式会把表达式包一层括号；尾部续行在包装后的错误里可能显示成别的位置。
    source_ends_with_line_continuation(source)
}

/// `token` 作为字面量时的类型名（给 `"is" with '<type>' literal` 文案）。
fn literal_warning_type(source: &str, token: &PythonToken) -> Option<&'static str> {
    match token.kind {
        PythonTokenKind::Str => Some("str"),
        PythonTokenKind::Bytes => Some("bytes"),
        PythonTokenKind::Number => {
            let text = token_text(source, token)?;
            if text.ends_with('j') || text.ends_with('J') {
                Some("complex")
            } else if text.starts_with("0x")
                || text.starts_with("0X")
                || text.starts_with("0b")
                || text.starts_with("0B")
                || text.starts_with("0o")
                || text.starts_with("0O")
            {
                Some("int")
            } else if text.contains('.') || text.contains('e') || text.contains('E') {
                Some("float")
            } else {
                Some("int")
            }
        }
        _ => None,
    }
}

/// 扫一个 `str`／`bytes` token，收集非法转义序列。`is_bytes` 区分 `\N`／`\u`／`\U`。
fn string_escape_warnings(
    source: &str,
    token: &PythonToken,
    is_bytes: bool,
    warnings: &mut Vec<PendingWarning>,
) {
    let Some(text) = token_text(source, token) else {
        return;
    };
    let Some(quote_index) = text
        .char_indices()
        .find(|(_, character)| *character == '\'' || *character == '"')
        .map(|(index, _)| index)
    else {
        return;
    };
    let prefix = &text[..quote_index];
    if prefix.contains('r') || prefix.contains('R') {
        return;
    }
    let rest = &text[quote_index..];
    let quote = match rest.chars().next() {
        Some(quote) => quote,
        None => return,
    };
    let triple = rest.starts_with("'''") || rest.starts_with("\"\"\"");
    let delimiter_length = if triple { 3 } else { 1 };
    let start = quote_index + delimiter_length;
    let closing = if triple {
        if quote == '\'' { "'''" } else { "\"\"\"" }
    } else if quote == '\'' {
        "'"
    } else {
        "\""
    };
    let end = if text.len() >= start + closing.len() && text.ends_with(closing) {
        text.len() - closing.len()
    } else {
        text.len()
    };
    if start > end {
        return;
    }
    let interior = &text[start..end];
    let mut characters = interior.chars().peekable();
    let mut line = token.start.0;
    while let Some(character) = characters.next() {
        if character == '\n' {
            line += 1;
            continue;
        }
        if character == '\r' {
            if characters.peek() == Some(&'\n') {
                characters.next();
                line += 1;
            }
            continue;
        }
        if character != '\\' {
            continue;
        }
        let Some(next) = characters.next() else {
            break;
        };
        if next == '\n' {
            line += 1;
            continue;
        }
        if next == '\r' {
            if characters.peek() == Some(&'\n') {
                characters.next();
            }
            line += 1;
            continue;
        }
        let valid = match next {
            '\\' | '\'' | '"' | 'a' | 'b' | 'f' | 'n' | 'r' | 't' | 'v' => true,
            '0'..='7' => true,
            'x' => true,
            'N' | 'u' | 'U' => !is_bytes,
            _ => false,
        };
        if !valid {
            warnings.push(PendingWarning {
                message: format!(
                    "\"\\{next}\" is an invalid escape sequence. Such sequences will not work in the future. Did you mean \"\\\\{next}\"? A raw string is also an option."
                ),
                line,
            });
        }
    }
}

fn is_warning_messages(source: &str, tokens: &[PythonToken]) -> Vec<PendingWarning> {
    let mut warnings = Vec::new();
    for index in 0..tokens.len() {
        let token = &tokens[index];
        if token.kind != PythonTokenKind::Name {
            continue;
        }
        if token_text(source, token) != Some("is") {
            continue;
        }
        let Some(after_is) = next_significant(tokens, index + 1) else {
            continue;
        };
        let (operator, suggestion, right_index) = if tokens[after_is].kind == PythonTokenKind::Name
            && token_text(source, &tokens[after_is]) == Some("not")
        {
            ("is not", "!=", next_significant(tokens, after_is + 1))
        } else {
            ("is", "==", Some(after_is))
        };
        let left_type = previous_significant(tokens, index)
            .and_then(|position| literal_warning_type(source, &tokens[position]));
        let right_type = right_index
            .and_then(|position| literal_warning_type(source, &tokens[position]));
        let Some(literal_type) = left_type.or(right_type) else {
            continue;
        };
        warnings.push(PendingWarning {
            message: format!(
                "\"{operator}\" with '{literal_type}' literal. Did you mean \"{suggestion}\"?",
            ),
            line: token.start.0,
        });
    }
    warnings
}

fn syntax_warning_type(instance: &Instance) -> Option<NonNull<crate::TypeObject>> {
    instance.type_named("SyntaxWarning")
}

fn emit_one_warning(
    instance: &Instance,
    hook: NonNull<Header>,
    category: NonNull<Header>,
    message: &str,
    filename: &str,
    line: u32,
    bound_function: bool,
) -> Result<(), ExecError> {
    let text = instance.new_str(message);
    let filename_value = instance.new_str(filename);
    let line_value = instance.new_int(i64::from(line));
    let args = [text, category, filename_value, line_value];
    let outcome = if bound_function {
        crate::executor::call::call_callable(instance, hook, None, args.to_vec(), Vec::new(), 0)
    } else {
        crate::executor::call::call_value(instance, hook, &args, &[])
    };
    instance.release(text);
    instance.release(filename_value);
    instance.release(line_value);
    let outcome = outcome?;
    instance.release(outcome);
    Ok(())
}

/// 在真正编译前发 `SyntaxWarning`。若 `warnings` 尚未导入则静默跳过（与
/// `warn_deprecation` 同口径，避免从 Rust 侧触发循环导入）；已导入时走
/// `warnings.warn_explicit(message, category, filename, lineno)`，使过滤器（含
/// `simplefilter('error', SyntaxWarning)`）与 `catch_warnings(record=True)` 都生效。
pub(crate) fn emit_syntax_warnings(
    instance: &Instance,
    source: &str,
    filename: &str,
) -> Result<(), ExecError> {
    if !source.contains('\\') && !source.contains("is") {
        return Ok(());
    }
    let Ok(tokens) = crate::python_tokens(source) else {
        return Ok(());
    };
    let mut warnings = Vec::new();
    for token in &tokens {
        match token.kind {
            PythonTokenKind::Str => string_escape_warnings(source, token, false, &mut warnings),
            PythonTokenKind::Bytes => string_escape_warnings(source, token, true, &mut warnings),
            _ => {}
        }
    }
    warnings.extend(is_warning_messages(source, &tokens));
    if warnings.is_empty() {
        return Ok(());
    }
    let Some(modules) = instance.modules() else {
        return Ok(());
    };
    let Some(warnings_module) = instance.dict_get(modules, "warnings") else {
        return Ok(());
    };
    let Some(hook) = attribute_optional_protocol(instance, warnings_module, "warn_explicit")?
    else {
        return Ok(());
    };
    let Some(category_type) = syntax_warning_type(instance) else {
        instance.release(hook);
        return Ok(());
    };
    let category = instance.type_value(category_type);
    // `warn_explicit` 是 `Lib/warnings.py` 里的普通函数（未绑定）；属性通道若把它包成
    // 绑定方法（理论上不会），也按同一条调用路径处理。
    let bound = instance.type_name(instance.type_of(hook)) == "method";
    for warning in warnings {
        if let Err(error) = emit_one_warning(
            instance,
            hook,
            category,
            &warning.message,
            filename,
            warning.line,
            bound,
        ) {
            // **`warnings.simplefilter('error', SyntaxWarning)`**（round 43）：
            // `warn_explicit` 把 SyntaxWarning 本身当异常抛；参照的 `compile()` 会把它
            // 转成 `SyntaxError`（`test_codeop.test_warning` 的 `assertRaises(SyntaxError)`）。
            if let ExecError::Raised { exception } = &error {
                if instance.is_subtype(instance.type_of(exception.get()), category_type.cast()) {
                    let message = warning.message.clone();
                    let line = warning.line;
                    exception.discard();
                    instance.release(category);
                    instance.release(hook);
                    let text = source
                        .lines()
                        .nth(line.saturating_sub(1) as usize)
                        .unwrap_or("");
                    return Err(syntax_error_at(
                        instance,
                        filename,
                        &message,
                        i64::from(line),
                        1,
                        0,
                        text,
                    ));
                }
            }
            instance.release(category);
            instance.release(hook);
            return Err(error);
        }
    }
    instance.release(category);
    instance.release(hook);
    Ok(())
}
