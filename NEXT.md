<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`df518edb`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`float` 构造补齐子类与 `__float__` 协议（返回子类时的弃用告警、`str` 子类 `__float__`、`float.__float__`）；`fromhex`/`from_number` 改为类方法并走子类完整构造协议；十六进制浮点改为任意精度整数＋一次 IEEE 最近偶数舍入（含次正规边界）；NaN 的标量 `==`/`!=` 与容器身份快路分开；`float()` 接受 `memoryview`；新增语料 **445/445**。
- **里程碑**：`test_configparser.py` **OK (skipped=5)**；`test_float` **Ran 54 tests（1F/1E/3S）**（`test_floatconversion`、`test_keywords_in_subclass`、`test_from_number`、`test_from_number_subclass`、`test_from_hex`、`test_subclass`、`test_float_memoryview`、`test_hash_nan` 等转绿；`test_math` 仍 **0F/0E/3S**）。
- **官方 survey**：刷新到 **165/397**；跑通 **34/165＝20.6%**（后续批次被卡住的测试终止，待 `--skip` 续跑）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **445/445**。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 的 `load_tests` 报 `TypeError: Expected a module: None`（`DocFileSuite` 路径），用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
- **下一批语义面**：`float` 的负数底数复数幂（`test_float_pow`）；`array` 元素存储与缓冲区（`test_non_numeric_input_types` 的 array 分支）；随后继续刷新官方 survey 并清 `test_*` 新差异。
