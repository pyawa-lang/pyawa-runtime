<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`2563a971`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`stop_iteration` 直接构造 `StopIteration` 时补挂 `__traceback__`（生成器耗尽路径不再丢回溯）⇒ `test_genexps` doctest 通过；`test_extcall` named-import 复跑通过；新增语料 **448/448**。
- **里程碑**：`test_float` **54 tests（0F/0E/3S）**；`test_math` **87 tests（0F/0E/3S）**；`test_getopt` **9 tests（OK, skipped=1）**；`test_extcall`／`test_genexps`（named-import）通过。
- **官方 survey**：已从零启动刷新（`--release --resume --reset-progress`，后台进行）；完成前不引用新通过率。旧快照为 173/397、35 ok（20.2%）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **448/448**。
- **新暴露的官方测试问题**：`test_descrtut` 需要 `__slots__` 实例属性限制；`test_deque` 栈溢出；`test_contextlib` 有 `__enter__`／traceback 差异；`test_eof` 为语法错误文案与子进程能力。刷新 survey 后再排下一批。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
