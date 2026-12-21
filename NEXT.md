<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`45665fa0`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：修类对象（`type` 实例）的 `__format__` 协议查找——按**元类 MRO**，不再误走类体里的实例 dunder；`format(type(...))` 与 f-string 对 type 对象不再报 `BUILD_STRING 只接线了 str`／`__format__ 需要 self`。新增语料 1 条，语料 **419/419**。
- **观测**：`test_configparser.py` 从 `BUILD_STRING` 中止推进到 **Ran 341 tests, 19 F / 36 E / 5 skipped**。
- **已同步**：`Lib/` 804 个文件（`sync_lib --check` 全一致）；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿。
- **下一步**：清 `test_configparser` 的 19F/36E；继续修已同步模块暴露的语义缺口；再取官方 survey 全量基线。
