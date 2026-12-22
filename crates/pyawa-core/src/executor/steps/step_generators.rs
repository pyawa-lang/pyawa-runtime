// SPDX-FileCopyrightText: 2026 baitang-bt
// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `executor` 的 `step_generators` 域：返回／让出／生成器创建。
//!
//! 从 `execute` 的分派臂**原样搬来**；由 `executor.rs` 的分派按 opcode 组调用。

use super::*;

pub(super) fn step_generators<'a>(instance: &'a Instance, frame: &Owned<'a, Frame>, code: &CodeObject, instruction: &Instruction, name: &str) -> Result<Step<'a>, ExecError> {
    match name {
                "RETURN_VALUE" => {
                    // 标签槽（小整数／None／bool）直接折成 `Value`，避免物化再 `value_from_raw`。
                    let tagged = frame.get().pop_tagged()?;
                    if let Some(number) = tagged.as_small_int() {
                        return Ok(Step::Return(Value::small_int(number)));
                    }
                    if tagged.is_none_tag() {
                        return Ok(Step::Return(Value::None));
                    }
                    if let Some(flag) = tagged.as_bool_tag() {
                        return Ok(Step::Return(Value::Bool(flag)));
                    }
                    let returned = tagged.into_owned_ptr(instance);
                    // **返回现场诊断** ✓（第 349 轮，门控 `PYAWA_RETURN_DEBUG=1`）：只看 `_find_new_` ✓，
                    // 用来分辨"没走到 return"✗ 与"调用机制把返回值丢了"✗（第 348 轮的设计 ✓）。
                    // **NULL 返回值诊断** ✓（第 628 轮，门控 `PYAWA_NULL_TRACE=1`）：谁把 VM 的 NULL 哨兵当值
                    // 返回了 ✓ —— 比"解包时才发现 NULL"近一步 ✓（`Lib/re/_compiler.py:541` 的 NULL 就是它 ✓）。
                    if crate::diag::flag_site!("PYAWA_NULL_TRACE")
                        && returned == instance.singletons().null()
                    {
                        eprintln!(
                            "[null-return] code={} site={}\n{}",
                            code.name(),
                            instance.current_site(),
                            std::backtrace::Backtrace::force_capture()
                        );
                    }
                    if crate::diag::flag_site!("PYAWA_RETURN_DEBUG") && code.name() == "_find_new_" {
                        // SAFETY: returned 由本帧值栈持有，存活。
                        let tn = unsafe { (&*returned.as_ptr()).ty().as_ref() }.name().to_owned();
                        eprintln!("[return] _find_new_ -> {tn} site={}", instance.current_site());
                    }
                    return Ok(Step::Return(value_from_raw(instance, returned)));
                }
                "YIELD_VALUE" => {
                    // 实测骨架：`YIELD_VALUE` 之后是 `RESUME`／`POP_TOP`。让出时把值栈交给
                    // 帧的恢复点（`BC-47`），并让 ip 指向**下一条**指令——恢复就从那里继续。
                    let value = frame.get().pop(instance)?;
                    // **A-2b**（round 42 扩到非生成器被委托对象）：标记"挂起于 `yield from`"
                    // （`_PyGen_yf` 等价判据）。只在**普通同步生成器**、且 `YIELD_VALUE` 的
                    // oparg 是 1（yield from／await 形态）且挂起点值栈有被委托对象时置位；
                    // `coroutine`／`async_generator` 的 await 循环不置位 ⇒ 它们的 throw／close
                    // 路径保持原样。**不再只认生成器接收者**：`yield from range(...)` 这类
                    // 非生成器同样要让 `gen.throw`／`gen.close` 看见它（PEP 380 的
                    // `send`／`throw`／`close` 属性探测）。
                    let suspended_yield_from = instruction.oparg == 1
                        && code.flags() & (0x80 | 0x100 | 0x200) == 0
                        && matches!(frame.get().peek(instance), Ok(_));
                    frame.get().set_suspended_yield_from(suspended_yield_from);
                    frame
                        .get()
                        .set_instruction_pointer(instruction.offset + instruction.size);
                    frame.get().suspend()?;
                    return Ok(Step::Yield(value));
                }
                "RETURN_GENERATOR" => {
                    // 本层的 `CALL` 在见到 `CO_GENERATOR` 时**已经**把帧包成生成器了，
                    // 所以这条指令在恢复执行时是空操作（它只负责"造并返回生成器"那一半）。
                }
        _ => unreachable!("step_generators 只接收本族的 opcode"),
    }
    Ok(Step::Continue)
}
