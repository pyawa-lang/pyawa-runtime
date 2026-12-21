<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`0cab9d21`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`math` 补齐余下 10 个公开名（acosh/asinh/atanh/comb/dist/erf/fma/gamma/perm/remainder），`math` 公开名达到 **62/62**；参数转换支持 `__float__`／`__index__`；修复 `erfc` 近似的指数符号错误；新增语料 **430/430**。
- **里程碑**：`test_configparser.py` **OK (skipped=5)**；`test_float` 现 **Ran 54 tests（18F/16E/3S）**。
- **官方 survey**：刷新到 **165/397**；跑通 **34/165＝20.6%**（后续批次被卡住的测试终止，待 `--skip` 续跑）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿。
- **已知偏差**：`erf`/`erfc` A&S 7.1.26、`gamma`/`lgamma` Lanczos；`comb`/`perm` 迭代上限 1e6。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 自己的 `load_tests` 在 Pyawa 上报 `TypeError: Expected a module: None`（`DocFileSuite` 路径），本轮新函数用函数级对拍验证。
