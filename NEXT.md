<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`2dc9d97e`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`math.fsum` 精确二进制累加；闭包分析只收名字读取（属性名不再误当自由变量，`INSTRUCTION_SET_VERSION` 4→5 清旧 `.pyac`）；`bin`/`oct`/`hex` 任意精度与 `__index__`；`nextafter` 缺省步长同号零、`atanh` 近 ±1 稳定、`sinh`/`cosh`/`expm1` 有限输入溢出、`hypot`/`dist` 按绝对值升序且 inf 吸收 NaN；`__float__`/`__index__` 描述符错误不再吞掉；新增语料 **440/440**。
- **里程碑**：`test_configparser.py` **OK (skipped=5)**；`test_float` **Ran 54 tests（18F/16E/3S）**。
- **官方 survey**：刷新到 **165/397**；跑通 **34/165＝20.6%**（后续批次被卡住的测试终止，待 `--skip` 续跑）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿。
- **已知偏差**：`erf`/`erfc` A&S 7.1.26、`gamma`/`lgamma` Lanczos；`comb`/`perm` 迭代上限 1e6；`factorial` 参数上限 `i64`。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 的 `load_tests` 报 `TypeError: Expected a module: None`（`DocFileSuite` 路径），用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、2F/0E/3S**。剩余失败：`test_mtestfile`（`erf`／`erfc`／`gamma`／`lgamma` 的精度、定义域与特殊值）、`testHypotAccuracy`（两参 hypot 1 ulp）。
