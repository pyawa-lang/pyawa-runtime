<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`5d0bd288`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`sys._getframemodulename` 改为沿 `current_frame`／`f_back` 链取模块名（先前只读生成器侧车栈，普通函数帧恒返 `None`）⇒ `doctest.DocTestSuite()` 的模块定位恢复；`test_getopt` 从加载失败转为 **OK (skipped=1)**；新增语料 **447/447**。
- **里程碑**：`test_float` **Ran 54 tests（0F/0E/3S）**；`test_math` **87 tests（0F/0E/3S）**；`test_getopt` **9 tests（OK, skipped=1）**；`test_configparser.py` **OK (skipped=5)**。
- **官方 survey**：旧快照 **165/397**；本轮修复前跑通 **34/165＝20.6%**（待用 `--resume` 刷新；`test_getopt` 已转绿）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **447/447**。
- **新暴露的官方测试问题**：许多 `load_tests` 已能加载后，`test_descrtut`／`test_extcall`／`test_genexps` 的 doctest 进入实现，差异集中在 traceback 呈现与异常文案；`test_deque` 出现栈溢出；`test_contextlib` 有 `__enter__`／traceback 差异。`test_math` 仍可用自定义 unittest 运行（直接 `load_tests` 的 `DocFileSuite` 尚待复测）。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
- **下一批语义面**：刷新官方 survey（`--resume`）；先处理 doctest traceback／异常文案与新增的 `test_deque` 栈溢出，再继续逐文件收敛。
