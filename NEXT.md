<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`164dd412`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `complex.__format__` 接线（新 `format_complex.rs`）：无类型无精度用复数 repr（整数不带 `.0`）、无类型有精度用 g 风格；显式 `f/e/g/n`，括号/符号/`#`/分组/宽度填充/NaN-Inf/纯虚规则，complex 专属零填充与 `=` 对齐错误。
  - `z` 负零强制完整接线：Spec 字段、int 整数类型拒绝（先校类型，再精度/z）、float 舍入后零判定、str 专用消息、complex 分量；f-string/`str.format` 的 WTF-8 快路径补类型与 z 校验。
  - 解析/钳制：显式 fill 后前导 `0` 归宽度；float `n` 改 g 风格（不做 locale 分组）；非有限 `%` 补后缀；整数精度报 `Precision not allowed in integer format specifier`。
  - 新增 `complex_format_surface.py`（probes a–h，**471/471**）。
- **里程碑**：对拍 **471/471**；`test_format` 18 tests＝**1F/4E/2 skip**（上一轮 3F/7E；`test_locale`／`test_negative_zero`／complex 三族转绿；剩余 4E 全为 bytes `%`，1F 为 `%r` 不可打印 Unicode repr）；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1105s）。
- **已知剩余缺口**：
  - `format`：bytes/bytearray 的 `%` 格式化未接线（`test_format` 的 `test_bytes_and_bytearray_format`／`test_common_format`／`test_nul`／`test_specifier_z_error` 末尾）；`%r` 对非可打印 Unicode（如 U+0378）仍直接输出（`test_str_format`）。
  - 整数格式：`,` 配非十进制类型应报 ValueError（`test_long.LongTest.test__format__` 首个失败）；`test_long.LongTest.test_format` 的 `int(got, 0)` 路径仍有大量既有错误（未定位）；`int.from_bytes` 在 int 子类上返回基类 int（`test_long.LongTest.test_from_bytes`）。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - `enumerate.__doc__` 仍为 None；`range_iterator.__setstate__` 未接、大整数 range 仍饱和；此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：bytes/bytearray `%` 格式化（可直接清 `test_format` 4 个 ERROR）、`%r` 非可打印 Unicode repr、整数 `,` 分组限制、`int.from_bytes` 子类返回。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1105s）；对拍 **471/471**；`test_format` 18 tests＝1F/4E/2 skip。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
