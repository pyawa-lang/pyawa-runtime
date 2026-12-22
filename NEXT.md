<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`9b15e24d`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：`float()` 字符串语法严格化（单符号、下划线、Unicode 十进制数字、保留原文的域错误消息）；新增 `float.__floor__`/`__ceil__`/`__trunc__`/`__truediv__` 类型与实例入口；`float()` 关键字参数校验（尊重子类自定义构造）；`float.fromhex` 的零尾数与溢出；`float` `repr` 指数两位格式；浮点 `%` 零结果取除数符号；新增语料 **442/442**。
- **里程碑**：`test_configparser.py` **OK (skipped=5)**；`test_float` **Ran 54 tests（9F/11E/3S）**（较上一轮 16F/15E 收敛；`test_math` 仍全绿）。
- **官方 survey**：刷新到 **165/397**；跑通 **34/165＝20.6%**（后续批次被卡住的测试终止，待 `--skip` 续跑）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 的 `load_tests` 报 `TypeError: Expected a module: None`（`DocFileSuite` 路径），用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
- **下一批语义面**：`test_float` 余下 `round()`（无数字、超大/超小 `ndigits`、inf/nan）、浮点格式化与 `repr` 细节、`float.__pow__` 的复数分支、`float` 子类/`__float__` 返回子类、`from_number`/`fromhex` 子类构造、`memoryview`/`array` 转换、`object.__hash__` 类型级描述符。
