// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

/// 目标帧是否在**当前执行链**上（轻量帧不维护 `FRAME_STACK`，必须沿 `current_frame` 的
/// `f_back` 链查；两者都是借用指针，帧在执行链上存活）。
fn is_executing(instance: &Instance, target: NonNull<Header>) -> bool {
    let mut cursor = instance.current_frame();
    let mut hops = 0usize;
    while let Some(frame) = cursor {
        if frame == target {
            return true;
        }
        // SAFETY: `cursor` 来自当前执行链，链上的帧存活。
        let current = unsafe { &*frame.as_ptr().cast::<Frame>() };
        cursor = current.f_back();
        hops += 1;
        if hops > 1_000_000 {
            break;
        }
    }
    false
}

/// **帧的属性面**（第 230 轮：`f_locals` ✓；task-26 补 `f_code`／`f_globals`／`f_lineno` ✓）。
///
/// 为什么要后三个：`traceback` 的失败格式化（`unittest` 的 FAIL／ERROR 输出）与
/// `unittest.result._is_relevant_tb_level`（`'__unittest' in tb.tb_frame.f_globals`）都要它们 ✓
/// —— `sys.exc_info()` 真实现之后（task-26），traceback 对象第一次真的进到 Python 侧 ✓
/// ⇒ 缺这三个属性 ⇒ `unittest` 的失败报告仍会 `AttributeError` 中断 ✗。
///
/// **`f_back` 链**（task-43）✓：帧入栈时由 `CurrentFrameGuard::install` 链上调用者帧（持有引用 ✓）——
/// `traceback.walk_stack`／`test_unicodedata` 那条路可用 ✓。
/// **`frame.clear()`**（round 126，`test_frame` 的 clear 一族 ✓）。
///
/// 语义照参照 3.14.4 实测：
/// - **执行中的帧** ⇒ `RuntimeError("cannot clear an executing frame")` ✓；
/// - **挂起帧**（生成器 `gi_frame`）⇒ `RuntimeError("cannot clear a suspended frame")` ✓；
/// - 死帧 ⇒ 释放**局部/值栈/cell/恢复点/回溯挂起**（含形参槽 ✓），保留 `code`／`globals`／
///   `namespace`／`f_builtins` ✓（`test_clear_does_not_clear_specials`）；
/// - 返回 `None` ✓。清完再 `clear()` 也幂等（都是 `None`／空）✓。
pub(crate) unsafe fn frame_clear_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(this) = bound else {
        return Err(instance.raise_builtin_error("TypeError", "descriptor 'clear' needs an argument"));
    };
    if !kwargs.is_empty() {
        return Err(instance.raise_builtin_error("TypeError", "clear() takes no keyword arguments"));
    }
    if !args.is_empty() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!("clear() takes no arguments ({} given)", args.len()),
        ));
    }
    // **执行中**（在调用栈上）⇒ 拒绝 ✓。`FRAME_STACK` 记的是"正在跑"的帧 ✓。
    let pointer = this.as_ptr() as usize;
    // 轻量帧（`FrameChainGuard::light`）不进入 `FRAME_STACK` ⇒ 只查侧车栈会漏掉正在执行的
    // 帧（`traceback.clear_frames` 在 `with` 的 `__exit__` 里清到调用者帧时直接
    // `StackUnderflow`）⇒ 再沿 `current_frame` 的 `f_back` 链查一遍。
    let executing = crate::builtin_objects::FRAME_STACK
        .lock()
        .map(|stack| stack.contains(&pointer))
        .unwrap_or(false)
        || is_executing(instance, this);
    if executing {
        return Err(instance.raise_builtin_error("RuntimeError", "cannot clear an executing frame"));
    }
    // SAFETY: this 是 frame 类型的存活对象（方法绑定契约）。
    let frame = unsafe { &*this.as_ptr().cast::<Frame>() };
    if frame.is_suspended() {
        return Err(instance.raise_builtin_error("RuntimeError", "cannot clear a suspended frame"));
    }
    frame.clear_for_python(instance);
    Ok(instance.retain(instance.singletons().none()))
}

