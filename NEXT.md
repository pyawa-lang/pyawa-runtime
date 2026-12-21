<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`0a03c29d`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`math` 补 `ldexp`／`frexp`／`exp2`／`ulp`（libm 依赖；`ldexp` 指数走任意精度整数）——`test_float` 不再因 `from math import ldexp` 在导入期失败；新增语料 **428/428**。
- **里程碑**：`test_configparser.py` **Ran 341 tests, OK (skipped=5)**。
- **官方 survey**：本轮刷新到 **165/397**；跑通 **34/165＝20.6%**（含 `test_configparser` 转 ok）；后续批次被卡住的测试终止，待加 `--skip` 后续跑。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿。
- **下一步**：`math` 还缺 `acosh/asinh/atanh/comb/dist/erf/fma/gamma/perm/remainder`；`test_float` 导入后现卡在 `float.hex`。
