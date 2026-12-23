<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`53d9ec9d`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `int(string, base)`：非 2 次幂 base 套 `sys.set_int_max_str_digits()` 位数上限（base 0 按解析出的 radix 判定；2／4／8／16／32 次幂 base 不设限）；`test_int_from_other_bases`、`test_power_of_two_bases_unlimited` 通过。
  - `int.__sizeof__`：按本实现 32 位 digit 布局自报 `36 + 4×ndigits`，并挂 `__basicsize__=36`／`__itemsize__=4`；`sys.getsizeof` 走 `__sizeof__`；`test_long.LongTest.test___sizeof__` 通过。
  - 整数真除法：所有 `int/int` 改走任意精度正确舍入（精确商余、半偶舍入、次正规／溢出／负零），`test_true_division`、`test_correctly_rounded_true_division` 通过；完整 `LongTest` 47 tests OK（skipped=7）。
  - 语料：新增 `int_sizeof_division_surface.py`（a–f，**474/474**）。
- **里程碑**：对拍 **474/474**；`test_long.LongTest` **47 tests OK（skipped=7）全绿**；`test_format` 18 tests OK（skipped=2）；`test_int` 的 `test_int_from_other_bases`／`test_power_of_two_bases_unlimited`／base 关键字四法通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1097s）。
- **已知剩余缺口**：
  - `test_int.IntTestCases` 全套 20 tests＝4F/9E/2 skip：`test_basic`（Unicode 空白未修剪）、`test_int_memoryview`／`test_non_numeric_input_types`（memoryview／array／str 子类等输入与显式 base 非字符串）、`test_unicode`（Unicode 十进制数字）、`test_error_message`（嵌入 NUL 的报错未 repr 转义）、`test_int_returns_int_subclass`（`__index__` 非 int 的 DeprecationWarning）、`test_int_subclass_with_int`（int 子类 `__int__` 覆写）、`test_underscores`（单参 `int("_100")` 未报错）。
  - `test_int.IntStrDigitLimitsTests` 全套 10 tests＝2E/1 skip：`test_denial_of_service_prevented_int_to_str`／`str_to_int` 仍 ERROR（其余 7 通过；本轮新过的 base 位数上限两项已绿）。
  - `array.__iter__` 仍是 `tolist` 快照（非惰性，迭代中修改数组与参照不同）。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - `enumerate.__doc__` 仍为 None；`range_iterator.__setstate__` 未接、大整数 range 仍饱和；此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **实现观测面（如实登记，不是语义缺口）**：`sys.int_info.bits_per_digit=32`；`int.__basicsize__/__itemsize__` 按本实现 32 位 digit 自报 `36/4`（CPython 为 30/4 与 24/4）。官方 `test_long.test___sizeof__` 按 `sys.int_info` 自适应通过；自建语料只断言自洽性。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`test_int.IntTestCases` 的输入面（Unicode 空白／数字、memoryview／array／str 子类、错误报文转义、int 子类 `__int__`、DeprecationWarning、下划线校验）与两个 DoS 数限测试；然后 array 惰性迭代、single 模式／`test_compile`／`dis`／`enumerate`／range。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1097s）；对拍 **474/474**；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）。
- **工具注记**：`int.__new__` 的 `int_dunder_new_native` 已列入 `is_default_new` 默认构造清单（否则 `int(base=...)` 会被当成用户覆写并丢关键字）；`int.__sizeof__` 按本实现的 32 位 digit 自报，不要把 CPython 的 24／30 直接硬套。`tools/gen_unicode.py` 现在同时生成核心 `unicode_printable.rs`；源码里 WTF-8 解码的 catch-all `Err(_)` 会触发 T-CX-20 棘轮，需改写成 `matches!` 或走白名单。编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
