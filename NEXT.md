<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`debb5bf8`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 个顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包（上游 testsuite ＋ 仓内 `Lib/test/` 补缺）运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：同步 52 个纯 Python stdlib 文件（`Lib/` 804 个文件、`sync_lib --check` 全一致）；判据① import 比例 **508/628＝80.9%**；同步刷新 PLAN／README 的当前数字。
- **剩余 .py**：`ctypes/` 6 个（按 `CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **已修**：轻量执行帧 `frame.clear()`；`EnvironmentError`／`IOError`；官方测试包被仓内 `test` 包遮住（survey/triage 合并）。
- **下一步**：修 compiler 缺口后补同步剩余 .py；续跑官方 survey；新同步模块暴露的语义缺口（如 `format(type)`／f-string 对 type 对象）逐条修。
- **验证**：`test_dict.py` 整文件跑通；`lib_compile` 全量通过；`check.py` 20/20、`slowcheck --release` 十二项全绿。
