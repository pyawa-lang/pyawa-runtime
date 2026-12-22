// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! **`builtins.compile()`**（task-43）：把源码编成本层的 **code 对象**（可交给 `exec()`／`eval()`）。
//!
//! 参照签名（3.14.4）：`compile(source, filename, mode, flags=0, dont_inherit=False, optimize=-1)`。
//!
//! **最小诚实面**（如实登记的偏差见下）：
//! - `source`：`str` ✓；`bytes` 按 PEP 263（BOM／前两行 `coding` 注释／默认 UTF-8）解码 ✓，
//!   AST 对象**未实现** ⇒ 诚实 `NotImplementedError`；
//! - `mode`：`"exec"`／`"eval"`／`"single"` ✓（`eval` 用"赋值到一个内部名字"包一层，与
//!   [`crate::Instance::eval_source`] 同一手法；`single` 按 `exec` 处理 ✗ 如实偏差：不打印交互式 repr）；
//! - `flags`：只接 `0` ✓（其余位如实 `NotImplementedError`）；
//! - `dont_inherit`／`optimize`：接受并**暂不参与发射**（本层没有优化器／特性继承）✓；
//! - 返回的 code 对象带**给定 filename** ✓（`co_filename`）、`co_name` 由编译单元给 ✓；
//! - 语法错 ⇒ `SyntaxError`（消息是本层编译器的文本；**未**对齐参照的 msg/offset 元组 ✗）。
//!
//! 与 `exec()`／`eval()` 的接口：`exec_code_public`／`eval_code_public`（stdlib 的 `exec`／`eval`
//! 内置在第一个实参是 code 对象时调它们 ✓）。

use crate::HotId;
use crate::builtin::compile_checks;
use core::ptr::NonNull;

use crate::CodeObject;
use crate::executor::ExecError;
use crate::header::Header;
use crate::instance::Instance;
use crate::refcount::Owned;

/// `eval` 模式的 code 对象把结果放在这个内部名字上（与 [`Instance::eval_source`] 同一手法 ✓；
/// 名字带前缀，避免和用户命名空间撞车 ✓）。
const EVAL_RESULT_NAME: &str = "__pyawa_compile_eval_result__";

/// 这个值是不是本层的 **code 对象**（stdlib 的 `exec`／`eval` 用它分流 ✓；不碰载荷布局 ✓）。
pub fn is_code_object(instance: &Instance, value: NonNull<Header>) -> bool {
    instance.hot_type(HotId::CodeObject)
        .is_some_and(|code_type| instance.type_of(value) == code_type)
}

/// 把编译器的 [`crate::compile::CompileError`] 变成可读消息（`SyntaxError` 的文本）。
fn compile_error_text(error: &crate::compile::CompileError) -> String {
    match error {
        crate::compile::CompileError::Syntax(message) => message.clone(),
        crate::compile::CompileError::Unsupported(message) => message.clone(),
        crate::compile::CompileError::TypeAssignment(message) => message.clone(),
        crate::compile::CompileError::Memory(message) => message.clone(),
    }
}

/// **把编译器的错误变成参照形状的 `SyntaxError`**（task-43）✓。
///
/// 参照 3.14.4 实测：`compile("x =", "<f>", "exec")` 的异常是
/// `SyntaxError('invalid syntax', ('<f>', 1, 4, 'x =\n', 1, 5))`，并有
/// `.msg`／`.filename`／`.lineno`／`.offset`／`.text`／`.end_lineno`／`.end_offset` 属性 ✓
/// —— `traceback` 的 SyntaxError 格式化与 `test_decorators.test_errors` 都要它们 ✓
///（先前只抛裸消息 ⇒ 运行器格式化时 `'SyntaxError' object has no attribute 'filename'` ✗）。
///
/// **如实偏差**：行/列是从本层编译器的消息里**尽力**解析的（消息文本尚未与参照逐字对齐）✗；
/// `text` 取源码对应那一行 ✓。
/// 从本层编译器的中文消息里尽力解析行／列（消息形如「…（第 1 行，列 2-2）」）。
fn syntax_location(source: &str, message: &str) -> (i64, i64, i64, String) {
    let mut lineno = 1i64;
    let mut offset = 0i64;
    let mut end_offset = 0i64;
    if let Some(position) = message.find("第 ") {
        let rest = &message[position + "第 ".len()..];
        let digits: String = rest.chars().take_while(|character| character.is_ascii_digit()).collect();
        if let Ok(value) = digits.parse::<i64>() {
            lineno = value;
        }
    }
    if let Some(position) = message.find("列 ") {
        let rest = &message[position + "列 ".len()..];
        let digits: String = rest.chars().take_while(|character| character.is_ascii_digit()).collect();
        if let Ok(value) = digits.parse::<i64>() {
            offset = value + 1;
        }
        if let Some(dash) = rest.find('-') {
            let trailing: String = rest[dash + 1..]
                .chars()
                .take_while(|character| character.is_ascii_digit())
                .collect();
            if let Ok(value) = trailing.parse::<i64>() {
                end_offset = value + 1;
            }
        }
    }
    let text = source
        .lines()
        .nth((lineno.max(1) - 1) as usize)
        .unwrap_or("")
        .to_owned();
    (lineno, offset, end_offset, text)
}

/// **把编译器的错误变成参照形状的 `SyntaxError`**（task-43）✓。
fn syntax_error(
    instance: &Instance,
    filename: &str,
    source: &str,
    message: &str,
) -> ExecError {
    let (lineno, offset, end_offset, text) = syntax_location(source, message);
    syntax_error_at(instance, filename, message, lineno, offset, end_offset, &text)
}

/// 与 [`syntax_error_at`] 同形，但异常类型可指定（给 `_IncompleteInputError` 用）。
fn syntax_like_error_at(
    instance: &Instance,
    syntax_type: Option<NonNull<crate::TypeObject>>,
    filename: &str,
    message: &str,
    lineno: i64,
    offset: i64,
    end_offset: i64,
    text: &str,
) -> ExecError {
    let message_value = instance.new_str(message);
    let filename_value = instance.new_str(filename);
    let text_value = instance.new_str(text);
    let lineno_value = instance.new_int(lineno);
    let offset_value = instance.new_int(offset);
    let end_lineno_value = instance.new_int(lineno);
    let end_offset_value = instance.new_int(end_offset);
    let location = instance.new_tuple(vec![
        instance.retain(filename_value),
        instance.retain(lineno_value),
        instance.retain(offset_value),
        instance.retain(text_value),
        instance.retain(end_lineno_value),
        instance.retain(end_offset_value),
    ]);
    let Some(syntax_type) = syntax_type else {
        return instance.raise_builtin_error("SyntaxError", message);
    };
    let exception = crate::executor::format::new_exception_with_args(
        instance,
        syntax_type,
        vec![instance.retain(message_value), location],
    );
    for (name, value) in [
        ("msg", message_value),
        ("filename", filename_value),
        ("lineno", lineno_value),
        ("offset", offset_value),
        ("text", text_value),
        ("end_lineno", end_lineno_value),
        ("end_offset", end_offset_value),
    ] {
        crate::executor::runtime::discard_exec_result(
            instance,
            instance.set_attribute_value(exception, name, value),
        );
        instance.release(value);
    }
    crate::executor::runtime::attach_traceback(instance, exception);
    ExecError::Raised { exception: crate::raise_guard::RaiseRef::from_owned(instance, exception) }
}

/// 用**显式位置**造 `SyntaxError`：源码解码错误（编码声明／非 UTF-8）没有本层 parser 消息里的
/// 中文行列标记，直接给出与参照同形的 `filename`／`lineno`／`offset`／`text` 属性。
pub(crate) fn syntax_error_at(
    instance: &Instance,
    filename: &str,
    message: &str,
    lineno: i64,
    offset: i64,
    end_offset: i64,
    text: &str,
) -> ExecError {
    syntax_like_error_at(
        instance,
        instance.hot_type(HotId::SyntaxError),
        filename,
        message,
        lineno,
        offset,
        end_offset,
        text,
    )
}

/// 编译期控制流用的 `_IncompleteInputError`（`codeop` 按它判断"还需要更多输入"）。
fn incomplete_input_error(
    instance: &Instance,
    filename: &str,
    source: &str,
    location_message: &str,
) -> ExecError {
    let (lineno, offset, end_offset, text) = syntax_location(source, location_message);
    let syntax_type = instance
        .type_named("_IncompleteInputError")
        .or_else(|| instance.hot_type(HotId::SyntaxError));
    syntax_like_error_at(
        instance,
        syntax_type,
        filename,
        "incomplete input",
        lineno,
        offset,
        end_offset,
        &text,
    )
}

/// 从"测试路径"的 code 模板复制出一个**带给定 filename** 的 code 对象 ✓。
///
/// 为什么要复制：`compile::instantiate` 的 `co_filename` 固定成 `<pyawa-test>`（测试路径的口径）；
/// `compile()` 要给**调用者给的 filename** ✓。常量／positions／异常表逐项搬（常量各 retain 一份 ✓）。
fn code_with_filename(
    instance: &Instance,
    template: &Owned<'_, CodeObject>,
    filename: &str,
) -> NonNull<Header> {
    let source = template.get();
    let code_type = instance.hot_type(HotId::CodeObject)
        .expect("CodeObject 在引导期已登记");
    let mut names: Vec<String> = Vec::new();
    let mut index = 0usize;
    while let Some(name) = source.name_at(index) {
        names.push(name.to_owned());
        index += 1;
    }
    let mut varnames: Vec<String> = Vec::new();
    index = 0;
    while let Some(name) = source.varname(index) {
        varnames.push(name.to_owned());
        index += 1;
    }
    let mut constants: Vec<Option<NonNull<Header>>> = Vec::with_capacity(source.const_count());
    for slot in 0..source.const_count() {
        match source.constant(slot) {
            Some(value) => {
                // SAFETY: 常量由模板持有，存活；新对象要自己那份。
                unsafe { instance.incref_object(value.as_ptr()) };
                constants.push(Some(value));
            }
            None => constants.push(None),
        }
    }
    let code = instance.alloc(CodeObject::new(
        code_type,
        source.name(),
        source.qualname().to_owned(),
        filename.to_owned(),
        source.firstlineno(),
        source.stacksize(),
        source.nlocals(),
        source.argcount(),
        source.posonlyargcount(),
        source.kwonlyargcount(),
        source.flags(),
        varnames,
        names,
        source.cellvars().to_vec(),
        source.freevars().to_vec(),
        source.code().to_vec(),
        source.exceptiontable().to_vec(),
        constants,
        source.positions().to_vec(),
    core::cell::RefCell::new(None)));
    code.into_raw().cast::<Header>()
}

/// 造一个执行 `code` 的帧并跑起来（`globals` 与 `locals` 不同时分别装 ✓）。
fn execute_code(
    instance: &Instance,
    code: NonNull<Header>,
    globals: Option<NonNull<Header>>,
    locals: NonNull<Header>,
) -> Result<(), ExecError> {
    if !is_code_object(instance, code) {
        return Err(ExecError::Unsupported {
            opcode: 0,
            what: "exec／eval：第一个实参不是本层的 code 对象",
        });
    }
    let frame_type = instance.hot_type(HotId::Frame).ok_or(ExecError::Unsupported {
        opcode: 0,
        what: "exec／eval：`frame` 类型未登记",
    })?;
    // 帧接手一份新引用 ⇒ 这里给 `Owned` 一份（其 Drop 归还 ✓）。
    // SAFETY: code 由调用方保证存活；guard 持有这份新引用。
    unsafe { instance.incref_object(code.as_ptr()) };
    let code_owned: Owned<'_, CodeObject> = Owned::new(code.cast::<CodeObject>(), instance);
    // SAFETY: locals 由调用方保证存活；帧接手一份新引用。
    unsafe { instance.incref_object(locals.as_ptr()) };
    let frame = crate::frame::Frame::for_code_with_namespace(frame_type, &code_owned, locals);
    if let Some(globals) = globals {
        if globals != locals {
            // SAFETY: globals 由调用方保证存活；`set_globals` 接手新引用。
            unsafe { instance.incref_object(globals.as_ptr()) };
            frame.set_globals(globals);
        }
    }
    let frame = instance.alloc(frame);
    crate::execute(instance, &frame).map(|_| ())
}

/// **`exec(code_obj, globals=None, locals=None)` 的核心面**（stdlib 的 `exec` 内置调它 ✓）。
pub fn exec_code_public(
    instance: &Instance,
    code: NonNull<Header>,
    globals: Option<NonNull<Header>>,
    locals: NonNull<Header>,
) -> Result<NonNull<Header>, ExecError> {
    // SAFETY: 调用方只把 code object 传进来（builtins 的信号派发已判过类型）。
    let code_ref = unsafe { &*code.as_ptr().cast::<CodeObject>() };
    let freevars = code_ref.nfreevars();
    if freevars != 0 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("code object requires a closure of exactly length {freevars}"),
        ));
    }
    execute_code(instance, code, globals, locals)?;
    Ok(instance.retain(instance.singletons().none()))
}

/// **`eval(code_obj, globals=None, locals=None)` 的核心面**：执行 `compile(…, "eval")` 产出的
/// code 对象并取回结果 ✓（内部名字契约见 [`EVAL_RESULT_NAME`] ✓）。
pub fn eval_code_public(
    instance: &Instance,
    code: NonNull<Header>,
    globals: Option<NonNull<Header>>,
    locals: NonNull<Header>,
) -> Result<NonNull<Header>, ExecError> {
    // SAFETY: 调用方只把 code object 传进来（builtins 的信号派发已判过类型）。
    if unsafe { &*code.as_ptr().cast::<CodeObject>() }.nfreevars() != 0 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "code object passed to eval() may not contain free variables",
        ));
    }
    execute_code(instance, code, globals, locals)?;
    // 结果落在**帧的命名空间**里（模块帧 ＝ `locals` ✓）——先查 `locals`，再兜底 `globals` ✓
    //（`eval(expr)` 的隐式命名空间：globals 是函数的 `__globals__`、locals 是 `f_locals` 快照 ✗
    // ⇒ 先查 globals 会拿不到结果 ✗，`test_decorators.test_dbcheck` 实测踩到 ✓）。
    let found = instance
        .dict_get(locals, EVAL_RESULT_NAME)
        .or_else(|| globals.and_then(|globals| instance.dict_get(globals, EVAL_RESULT_NAME)));
    match found {
        Some(value) => Ok(instance.retain(value)),
        None => Ok(instance.retain(instance.singletons().none())),
    }
}

/// **调用者帧的隐式命名空间**（`eval(src)`／`exec(src)` 无命名空间时用 ✓；task-43 顺带补齐）：
/// `globals` ＝ 当前帧的有效全局映射（**新引用**，可能 `None` ✓）；`locals` ＝ 当前帧的
/// `f_locals` 快照（**新引用**，一定是 `dict` ✓）。没有当前帧 ⇒ 只给一个空 `dict` ✓。
pub fn implicit_namespaces(instance: &Instance) -> (Option<NonNull<Header>>, NonNull<Header>) {
    match instance.current_frame() {
        Some(frame) => {
            // SAFETY: 当前帧由执行器守卫持有，存活。
            let frame_ref = unsafe { &*frame.as_ptr().cast::<crate::frame::Frame>() };
            let globals = frame_ref.effective_globals().map(|value| instance.retain(value));
            (globals, frame_ref.locals_snapshot(instance))
        }
        None => (None, instance.new_dict()),
    }
}

/// **`eval(源码, …)` 的核心面**（stdlib 的 `eval` 内置在 sources 是 str 时用 ✓）：
/// 与 [`crate::Instance::eval_source`] 同一手法（赋值到内部名字再取回 ✓），但允许
/// `globals`／`locals` 分开给 ✓。
pub fn eval_source_public(
    instance: &Instance,
    source: &str,
    globals: Option<NonNull<Header>>,
    locals: NonNull<Header>,
) -> Result<NonNull<Header>, ExecError> {
    let wrapped = format!("{EVAL_RESULT_NAME} = (\n{source}\n)\n");
    let unit = crate::compile::compile(
        &wrapped,
        "<eval>",
        crate::compile::Mode::PurePython,
        crate::compile::CheckTier::Shallow,
        0,
    )
    .map_err(|error| match error {
        crate::compile::CompileError::Memory(message) => {
            instance.raise_builtin_error("MemoryError", &message)
        }
        _ => instance.raise_builtin_error("SyntaxError", &compile_error_text(&error)),
    })?;
    let template = crate::compile::instantiate(instance, &unit);
    let code = code_with_filename(instance, &template, "<eval>");
    execute_code(instance, code, globals, locals)?;
    // SAFETY: code 是 code_with_filename 给的新引用；用完归还。
    unsafe { instance.release_object(code.as_ptr()) };
    // 结果落在**本次执行的命名空间**里：模块级代码的 `STORE_NAME` 写的是**locals** ✗ ——
    // 先前先查 `globals` ✗ ⇒ 在函数里 `eval("False")` 取不回结果（拿到 `None` ✗，
    // `test_bool.test_repr` 的 `eval(repr(False))` 同型 ✓）。与 `eval_code_public` **同一口径**：
    // **先 locals、再 globals** ✓。
    let found = instance
        .dict_get(locals, EVAL_RESULT_NAME)
        .or_else(|| globals.and_then(|globals| instance.dict_get(globals, EVAL_RESULT_NAME)));
    match found {
        Some(value) => Ok(instance.retain(value)),
        None => Ok(instance.retain(instance.singletons().none())),
    }
}

/// **`builtins.compile()`** ✓（task-43）。参数装配：前 6 个名字位置／关键字都认 ✓。
pub fn compile_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, ExecError> {
    const NAMES: [&str; 6] = [
        "source",
        "filename",
        "mode",
        "flags",
        "dont_inherit",
        "optimize",
    ];
    if args.len() > NAMES.len() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "compile() takes at most {} arguments ({} given)",
                NAMES.len(),
                args.len()
            ),
        ));
    }
    let mut values: [Option<NonNull<Header>>; NAMES.len()] = [None; NAMES.len()];
    for (index, value) in args.iter().enumerate() {
        values[index] = Some(*value);
    }
    for (key, value) in kwargs {
        let Some(name) = instance.text_of(*key) else {
            continue;
        };
        // **`_feature_version`**（round 85）：`inspect.signature` 解析文本签名时走
        // `ast.parse(..., _feature_version=...)` ⇒ `compile()` 要收下这个**私有**关键字 ✓
        // （参照的 `compile` 同款；本层不做版本特性开关，值忽略 ✓）。
        if name == "_feature_version" {
            continue;
        }
        let Some(position) = NAMES.iter().position(|candidate| *candidate == name) else {
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("compile() got an unexpected keyword argument '{name}'"),
            ));
        };
        if values[position].is_some() {
            return Err(instance.raise_builtin_error(
                "TypeError",
                &format!("compile() got multiple values for argument '{name}'"),
            ));
        }
        values[position] = Some(*value);
    }
    let Some(source_value) = values[0] else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "compile() missing required argument 'source' (pos 1)",
        ));
    };
    let Some(filename_value) = values[1] else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "compile() missing required argument 'filename' (pos 2)",
        ));
    };
    let Some(mode_value) = values[2] else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "compile() missing required argument 'mode' (pos 3)",
        ));
    };
    let Some(filename) = instance.text_of(filename_value).map(str::to_owned) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "compile() arg 2 must be a string",
        ));
    };
    // source：str ✓／bytes 按 PEP 263 解码 ✓／AST 对象如实未实现。
    let source = if let Some(text) = instance.text_of(source_value) {
        text.to_owned()
    } else if let Some(bytes) = instance.bytes_value(source_value) {
        crate::builtin::source_encoding::decode_source_bytes(instance, bytes, &filename)?
    } else {
        let type_name = instance.type_name(instance.type_of(source_value));
        if type_name.contains("AST") || instance.type_name(instance.type_of(source_value)).is_empty() {
            return Err(ExecError::Unsupported {
                opcode: 0,
                what: "compile()：AST 对象作为 source 尚未接线",
            });
        }
        return Err(instance.raise_builtin_error(
            "TypeError",
            "compile() arg 1 must be a string, bytes or AST object",
        ));
    };
    let Some(mode) = instance.text_of(mode_value).map(str::to_owned) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "compile() arg 3 must be a string",
        ));
    };
    if !matches!(mode.as_str(), "exec" | "eval" | "single") {
        return Err(instance.raise_builtin_error(
            "ValueError",
            "compile() mode must be 'exec', 'eval' or 'single'",
        ));
    }
    // flags：只接 0（`PyCF_ONLY_AST` 等如实未实现）。
    let flags = match values[3] {
        None => 0i64,
        // **`__index__` 也要认**（round 69，参照走 `PyNumber_Index` ✓）：`test_call` 的
        // `test_fastcall_clearing_dict` 传 `IntWithDict`（`__index__` 返回 0）✓。
        Some(value) => instance
            .index_value(value)?
            .ok_or_else(|| {
                instance.raise_builtin_error("TypeError", "compile() arg 4（flags）要整数")
            })?,
    };
    // **`flags` 的已知位**（`P3-42`）：
    // * 参照内部位：`PyCF_DONT_IMPLY_DEDENT`(0x200)／`PyCF_ALLOW_INCOMPLETE_INPUT`(0x4000)
    //   —— `Lib/codeop.py` 正是靠它们。round 43 起实现不完整输入判定：编译错误按词法／
    //   错误文本分类后抛 `_IncompleteInputError`（判据见 `compile_checks`）；两者同给时
    //   `single` 的复合语句还要求末尾换行；
    // * `PyCF_ONLY_AST`(0x400)／`PyCF_ALLOW_TOP_LEVEL_AWAIT`(0x2000) —— 已知但**尚未接线**
    //   ⇒ 诚实 `NotImplementedError`；
    // * `__future__` 的 `CO_FUTURE_*` 位（`Lib/__future__.py` 的 `compiler_flag`，0x10 与
    //   0x20000…0x1000000）：Py3 下它们多数是默认语义 ⇒ 收下（此前 `test_flufl` 的
    //   `compile(..., __future__.CO_FUTURE_BARRY_AS_BDFL)` 报 unrecognised ✗）；
    //   **`CO_FUTURE_BARRY_AS_BDFL`(0x400000) 除外** —— 它改语法（`<>`），本层解析器不支持 ⇒
    //   诚实 `NotImplementedError`（不静默忽略 ✗）；
    // * 其它位 ⇒ 参照的 `ValueError: compile(): unrecognised flags` ✓（实测）。
    const PYCF_DONT_IMPLY_DEDENT: i64 = 0x200;
    const PYCF_ONLY_AST: i64 = 0x400;
    const PYCF_ALLOW_INCOMPLETE_INPUT: i64 = 0x4000;
    const PYCF_ALLOW_TOP_LEVEL_AWAIT: i64 = 0x2000;
    const CO_NESTED: i64 = 0x10;
    const CO_FUTURE_FLAGS: i64 = 0x20000
        | 0x40000
        | 0x80000
        | 0x100000
        | 0x200000
        | 0x800000
        | 0x1000000;
    const CO_FUTURE_BARRY_AS_BDFL: i64 = 0x400000;
    let accepted = PYCF_DONT_IMPLY_DEDENT
        | PYCF_ONLY_AST
        | PYCF_ALLOW_INCOMPLETE_INPUT
        | PYCF_ALLOW_TOP_LEVEL_AWAIT
        | CO_NESTED
        | CO_FUTURE_FLAGS
        | CO_FUTURE_BARRY_AS_BDFL;
    let unknown = flags & !accepted;
    if unknown != 0 {
        return Err(instance.raise_builtin_error("ValueError", "compile(): unrecognised flags"));
    }
    if flags & PYCF_ONLY_AST != 0 {
        // **`PyCF_ONLY_AST`**（round 86）：交给 `_ast` 模块登记的解析回调（core 不依赖 stdlib ✓）。
        // 目前只实现"**签名解析所需的最小面**"（`def foo(<参数表>): pass` 的 Module/FunctionDef/
        // arguments/arg 节点）——`inspect.signature` 的文本签名路径正好只用这些 ✓；
        // 完整 AST（任意源码）仍留后续轮（回调对不认识的形状**如实报错**，不造假值 ✓）。
        let Some(parser) = instance.ast_parser() else {
            return Err(ExecError::Unsupported {
                opcode: 0,
                what: "compile()：`PyCF_ONLY_AST`（AST 解析回调未登记）",
            });
        };
        return parser(instance, &source, &filename);
    }
    if flags & PYCF_ALLOW_TOP_LEVEL_AWAIT != 0 {
        return Err(ExecError::Unsupported {
            opcode: 0,
            what: "compile()：`PyCF_ALLOW_TOP_LEVEL_AWAIT` 尚未接线",
        });
    }
    if flags & CO_FUTURE_BARRY_AS_BDFL != 0 {
        return Err(ExecError::Unsupported {
            opcode: 0,
            what: "compile()：`CO_FUTURE_BARRY_AS_BDFL`（`<>` 语法）尚未接线",
        });
    }
    // optimize：接受 `-1`（默认）／0..2；本层**没有优化器** ⇒ 暂不参与发射 ✓（不影响产物语义）。
    let optimize = match values[5] {
        None => -1i64,
        // 参照走 `PyNumber_Index` ✓（`IntWithDict.__index__` 返回 0 那类 ✓，round 69）。
        Some(value) => instance.index_value(value)?.ok_or_else(|| {
            instance.raise_builtin_error("TypeError", "compile() arg 6（optimize）要整数")
        })?,
    };
    let optimization = u8::try_from(optimize.clamp(0, 2)).unwrap_or(0);
    // **`SyntaxWarning`**（round 43）：非法转义 / `is` 与字面量比较。先于编译发；过滤成
    // error 时 `warn_explicit` 抛出的 SyntaxWarning 转成 `SyntaxError` 返回（与参照一致）。
    compile_checks::emit_syntax_warnings(instance, &source, &filename)?;
    // `eval` 模式：赋值到内部名字（与 `Instance::eval_source` 同一手法 ✓）。保留 `source`
    // 本体给诊断（不完整判定／SyntaxWarning 只该看调用者给的源码）。
    let eval_wrapped = (mode == "eval").then(|| format!("{EVAL_RESULT_NAME} = (\n{source}\n)\n"));
    let wrapped: &str = eval_wrapped.as_deref().unwrap_or(source.as_str());
    // **`single` 模式**：顶层表达式语句要经 `sys.displayhook` 显示（参照的交互模式 ✓）——
    // 走 `compile_interactive`（round 51）；先前按 exec 处理 ✗ ⇒ doctest 的每个表达式都
    // "Got nothing" ✗（`test_unpack_ex`／`test_pep646_syntax` 的 1F 就是这条）。
    let map_compile_error = |error: crate::compile::CompileError| -> ExecError {
        if let crate::compile::CompileError::Memory(message) = &error {
            return instance.raise_builtin_error("MemoryError", message);
        }
        let parser_message = compile_error_text(&error);
        if flags & PYCF_ALLOW_INCOMPLETE_INPUT != 0
            && compile_checks::compile_error_indicates_incomplete(&parser_message, &source)
        {
            return incomplete_input_error(instance, &filename, wrapped, &parser_message);
        }
        syntax_error(instance, &filename, wrapped, &parser_message)
    };
    let outcome = if mode == "single" {
        crate::compile::compile_interactive_checked(
            wrapped,
            &filename,
            crate::compile::Mode::PurePython,
            crate::compile::CheckTier::Shallow,
            optimization,
            flags & PYCF_ALLOW_INCOMPLETE_INPUT != 0,
        )
    } else {
        crate::compile::compile(
            wrapped,
            &filename,
            crate::compile::Mode::PurePython,
            crate::compile::CheckTier::Shallow,
            optimization,
        )
        .map(Some)
    };
    let unit = match outcome {
        Ok(Some(unit)) => unit,
        Ok(None) => return Err(incomplete_input_error(instance, &filename, wrapped, "")),
        Err(error) => return Err(map_compile_error(error)),
    };
    // **`PyCF_DONT_IMPLY_DEDENT` + `PyCF_ALLOW_INCOMPLETE_INPUT`**（round 43）：`codeop` 的
    // 常态组合。`single` 下无末尾换行的复合语句／空源码，以及 `eval` 的空源码，参照在
    // 编译成功前仍视为不完整（见 `compile_checks::successfully_compiled_source_is_incomplete`）。
    if flags & PYCF_DONT_IMPLY_DEDENT != 0
        && flags & PYCF_ALLOW_INCOMPLETE_INPUT != 0
        && compile_checks::successfully_compiled_source_is_incomplete(&source, &mode)
    {
        return Err(incomplete_input_error(instance, &filename, &source, ""));
    }
    let template = crate::compile::instantiate(instance, &unit);
    Ok(code_with_filename(instance, &template, &filename))
}
