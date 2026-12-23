<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`429e2587`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `int()` 输入面：Unicode 空白与 Unicode 十进制数字（新增 core 生成表 `unicode_decimal.rs`，探测 `unicodedata.decimal`）、str／bytes／bytearray 子类、单参 memoryview／array、原对象 `repr` 报错、单参下划线校验、int 子类走 `__int__`。`IntTestCases` 由 4F/9E/2 skip 变为 **1F/0E/2 skip**；此前失败的 8 个输入方法全部通过。
  - `int` → str 位数上限：先按位长保守下界（`30102/100000 < log10(2)`）快速拒绝，再走完整十进制转换后的精确检查；`IntStrDigitLimitsTests` **10 tests OK（skipped=1）**，两个 DoS 测试（性能断言）转为通过。
  - 多上下文管理器 `with`：补齐异常表两处——内层清理块尾段／层清理抛错 → 下一层清理块，内层正常 `__exit__` 调用抛错 → 下一层清理块；修复 `with (Suppress(), Log())` 的异常抑制与 `testExceptionInExit`。`test_with` 54 tests＝6F/0E（剩余为既有语法／回溯缺口）。
  - 语料：新增 `int_input_surface.py`（a–g）与 `with_multi_exception.py`（a–f），**476/476**。
- **里程碑**：对拍 **476/476**；`IntTestCases` **1F/0E/2 skip**（仅 `test_int_returns_int_subclass` 的 DeprecationWarning 断言）；`IntStrDigitLimitsTests` **全绿**（10 tests OK，skipped=1）；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝6F/0E（`testExceptionInExit` 已过）；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1109s）。
- **已知剩余缺口**：
  - `test_int.IntTestCases.test_int_returns_int_subclass`：`_warnings` 仍是名称级 stub（无真实警告通道），`__int__`／`__index__` 返回 bool 的 DeprecationWarning 未发；值的转换结果已一致。
  - `test_with` 54 tests 仍 6F/0E：`with ... as None` 应报 SyntaxError（3 个 `testAssignmentTo*NoneError`）；异常回溯的源行文本为空（`testExceptionLocation` 的 InitRaises／EnterRaises／ExitRaises 三个分支）。
  - `array.__iter__` 仍是 `tolist` 快照（非惰性，迭代中修改数组与参照不同）。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - `enumerate.__doc__` 仍为 None；`range_iterator.__setstate__` 未接、大整数 range 仍饱和；此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **实现观测面（如实登记，不是语义缺口）**：`sys.int_info.bits_per_digit=32`；`int.__basicsize__/__itemsize__` 按本实现 32 位 digit 自报 `36/4`（CPython 为 30/4 与 24/4）。官方 `test_long.test___sizeof__` 按 `sys.int_info` 自适应通过；自建语料只断言自洽性。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：真实 warnings 通道（先接 `DeprecationWarning` 到 `__int__`／`__index__` 返回非精确 int，清 `test_int_returns_int_subclass`）；`test_with` 的 `with ... as None` SyntaxError 校验与回溯源行文本；然后 array 惰性迭代、single 模式／`test_compile`／`dis`／`enumerate`／range。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1109s）；对拍 **476/476**；`IntTestCases` 1F/0E/2 skip；`IntStrDigitLimitsTests` 10 tests OK（skipped=1）；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝6F/0E。
- **工具注记**：`tools/gen_unicode.py` 现在除核心 `unicode_printable.rs` 外还生成核心 `unicode_decimal.rs`（`int` 解析用）；参照 Unicode 数据变化时须重跑。`int()` 的文本／buffer／radix 解析拆到 `builtin/int_input.rs`，`int.rs` 留在 800 行内。多上下文 `with` 的异常表两处补项在 `compile/emitter/control/flow.rs`，深度一律 `handler_depth + 2×index`、目标为下一层 cleanup 起点；`test_with.testExceptionInExit` 守着正常退出路径。`_warnings` 仍只有名称（`warn`／`warn_explicit`／`filters_mutated`／`_filters_mutated`／`get_filters`），没有真实警告通道。`int.__new__` 的 `int_dunder_new_native` 已列入 `is_default_new` 默认构造清单（否则 `int(base=...)` 会被当成用户覆写并丢关键字）；`int.__sizeof__` 按本实现的 32 位 digit 自报，不要把 CPython 的 24／30 直接硬套。源码里 WTF-8 解码的 catch-all `Err(_)` 会触发 T-CX-20 棘轮，需改写成 `matches!` 或走白名单；编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
