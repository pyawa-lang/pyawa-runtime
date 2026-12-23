<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`94cf6a35`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `int` 基础语义：`int(text, 0)` 收普通十进制与前缀后下划线，前导零按参照（全零收、带非零拒）；`int(..., base=...)` 关键字只收 `base`（必须带位置串）、base 支持 `__index__`、超大 base 报 ValueError；`int.from_bytes` 独立到 `int_from_bytes.rs` 并注册为类方法，子类走完整 `__new__`／`__init__`，源收 bytes-like／memoryview／`__bytes__`／可迭代，拒绝 `str` 且限制参数个数；`bool.from_bytes` 保持 bool 单例。
  - 新增 `int.is_integer()`／`as_integer_ratio()`；`round(int, -n)` 半偶舍入（任意精度）；移位负量（含巨负）报 ValueError、`0 << 任意非负大位移` 为 0。
  - 整数格式：分组符按类型校验（`,` 只允许十进制；`_` 另允许二／八／十六进制；`n`／`c`／`s` 等拒绝）；`c` 的符号与 `#` 拒绝；新增 `GroupingWithType`／`CharFlag` 错误。
  - 精确 int↔float：新增 `BigInt::cmp_f64`（按 f64 位分解，不折 f64），比较与相等统一走它；修正 inf／巨大整数、2^53 精度比较。
  - `array.__iter__` 接线（经 `tolist` 快照；非惰性偏差已在模块头登记）。
  - 语料：新增 `int_from_bytes_surface.py`（a–j，**473/473**）。
- **里程碑**：对拍 **473/473**；`test_format` 18 tests＝0F/0E/2 skip（全绿）；`test_long.LongTest` 47 tests＝**1F/1E/7 skip**（仅剩 `test___sizeof__`、`test_correctly_rounded_true_division`）；`test_int` 的 `test_keyword_args`／`test_int_base_limits`／`test_int_base_bad_types`／`test_int_base_indexable` 通过；`test_bool.test_from_bytes`／`test_subclass` 通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1049s）。
- **已知剩余缺口**：
  - `test_long.LongTest.test___sizeof__`：缺 `int.__itemsize__`／`__basicsize__` 与按参照数字位数计算的 `int.__sizeof__`（含子类继承）。
  - `test_long.LongTest.test_correctly_rounded_true_division`：整数真除法存在双重舍入，需正确舍入实现。
  - `test_int.IntStrDigitLimitsTests.test_int_from_other_bases`：非 2 次幂 base 的 `int(string, base)` 未套 `sys.set_int_max_str_digits()` 上限（2／4／8／16／32 次幂 base 不设限）；本轮实测 base 3／36 共 2 个失败。
  - `array` 的 `__iter__` 是 `tolist` 快照（非惰性，迭代中修改数组与参照不同）。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - `enumerate.__doc__` 仍为 None；`range_iterator.__setstate__` 未接、大整数 range 仍饱和；此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`test_long` 的 `__sizeof__` 与真除法正确舍入、`test_int` 的非 2 次幂 base 位数上限；然后 single 模式／`test_compile`／`dis`／`enumerate`／range 等。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1049s）；对拍 **473/473**；`test_format` 18 tests＝0F/0E/2 skip；`test_long.LongTest` 47 tests＝1F/1E/7 skip。
- **工具注记**：`int.__new__` 的 `int_dunder_new_native` 已列入 `is_default_new` 默认构造清单（否则 `int(base=...)` 会被当成用户覆写并丢关键字）；`tools/gen_unicode.py` 现在同时生成核心 `unicode_printable.rs`；源码里 WTF-8 解码的 catch-all `Err(_)` 会触发 T-CX-20 棘轮，需改写成 `matches!` 或走白名单。编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
