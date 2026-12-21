<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`1667ecaa`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`bytes.join` 改走迭代器协议（接受生成器／任意可迭代），非可迭代报 `can only join an iterable`，元素错误保持 `sequence item N: expected a bytes-like object, …`；新增语料 **427/427**。
- **里程碑**：`test_configparser.py` **Ran 341 tests, OK (skipped=5)**；`test_codecs.py` 不再因 `bytes(<可迭代>)` 状态 5 中断（现可跑完，余 24F/298E，多为 UTF-16/32 等尚未覆盖的 codec）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿。
- **下一步**：重跑官方 `Lib/test` survey 更新保证层进度基线；随后按可编译/可运行剩余缺口选择下一处。
