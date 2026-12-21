<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`d02cb41c`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 个顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包（上游 testsuite ＋ 仓内 `Lib/test/` 补缺）运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：修轻量执行帧的 `frame.clear()` 检测（`FrameChainGuard::light` 不进 `FRAME_STACK` ⇒ `assertRaises`／`traceback.clear_frames` 曾触发 `StackUnderflow`）；补回 `EnvironmentError`／`IOError` 历史别名（`is OSError`）。
- **基线**：官方 survey 部分跑过 176/397（修帧检测前：ok 23／runtime 142／unimplemented 9／timeout 1／syntax 1）；合并测试包前的假失败已由本轮工具修为真。
- **验证**：`test_dict.py` 整文件跑通；`test_pickle.py` 推进到缺 `resource` 模块；`check.py` 20/20、`slowcheck --release` 十二项全绿。
- **下一步**：续跑官方 survey 取全量基线；按失败签名筛出保证层内真缺口，逐轮修并补对拍语料／回归；重跑受影响测试与双闸门。
