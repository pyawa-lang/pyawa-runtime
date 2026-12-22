<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`27b3a0d9`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`_opcode.get_specialization_stats()` 落地（无特化 ⇒ `None`）；Python 可见 `_opcode.stack_effect` 把 Pyawa 专有指令（`PYAWA_SPECIFIC` 231–233）当作未定义而报 `ValueError`；`_opcode.stack_effect` 与 `opcode.rs` 包装共用同一份仅关键字 `jump` 参数解析；`test__opcode` 7 项通过；新增语料 **449/449**。
- **里程碑**：`test_float` **54 tests（0F/0E/3S）**；`test_math` **87 tests（0F/0E/3S）**；`test_getopt` **9 tests（OK, skipped=1）**；`test_extcall`／`test_genexps`（named-import）通过；`test__opcode` **7 tests OK**。
- **官方 survey**：已从零刷新，但进程在 168/397 时被平台终止；当前快照 **168 已跑，38 ok（22.6% of surveyed）**。下一轮用 `--resume` 继续补齐（不再 reset）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **449/449**。
- **新暴露的官方测试问题**：`test_descrtut` 需要 `__slots__` 实例属性限制；`test_deque` 栈溢出；`test_contextlib`／`test_contextlib_async` 有 `__enter__`／traceback 差异；`test_eof` 为语法错误文案与子进程能力；`test_complex` 的 complex 子类构造未接线。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
