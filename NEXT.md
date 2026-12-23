<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`6d48915f`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - 补 set 方法：`symmetric_difference`（set／frozenset 共用，结果类型跟随接收者）、`difference_update`／`intersection_update`（`*others`，0 个／多个参数）、`symmetric_difference_update`（恰一参数）；临时 set 负责去重、不可哈希与用户 `__hash__` 异常；`intersection`／`difference` 重写为基于临时 set，修复 frozenset 结果类型与不可哈希报错。
  - 补齐 set／frozenset 子类相等性：`values_equal` 的 set 族判断改用 `hot_subtype_of_any`，`S([1]) == S([1])`、`S([1]) == set([1])`、`FS([1]) == frozenset([1])`、`S([1]) == frozenset([1])` 全部对齐 CPython。子类定向测试（union／intersection／difference／symmetric／update／copy）通过。
  - 文案：`intersection`／`intersection_update` 的不可哈希参数报 `unhashable type: 'list'`，其余 set 方法保持 `cannot use ... as a set element ...`；均与 CPython 一致。
  - 新增 `set_result_with_type`（`frozenset` 接收者返回 `frozenset`，其余返回 `set`）；union／copy／intersection／difference／symmetric 共用。
  - 语料：新增 `set_operation_surface.py`（a–t），**482/482**。
- **里程碑**：对拍 **482/482**；完整 `test_int` **52 tests OK（skipped=10）**；`TestSet`／`TestFrozenSet` 的 union／intersection／difference／symmetric_difference 与三个 update 通过；`TestSetSubclass`／`TestFrozenSetSubclass` 的对应方法与 copy 通过；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝3F/0E（仅回溯源行）；`test_listcomps` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1090s）。
- **已知剩余缺口**：
  - **用户 `__hash__` 抛 `TypeError` 的 set element 包装**：CPython 会改写成 `cannot use '<类型>' as a set element (<原消息>)`；本层目前原样传播原始 `TypeError`（`KeyError` 等已按参照传播）。
  - `test_set` 仍非全绿：尚未覆盖 `SetSubclassWithSlots` 等更宽的子类／pickling／压力路径及既有超时；本轮只做基类与普通子类的定向方法。
  - `test_with` 54 tests 仍 3F：`testExceptionLocation` 的 InitRaises／EnterRaises／ExitRaises 回溯源行文本为空。嵌套函数 `co_filename` 仍是 `<pyawa-test>`（为避免 `inspect` 走 `ast.parse` 的取舍）。
  - `test_grammar` 整文件编译卡在 `SyntaxError: f-string 里跨行的表达式尚未接线`（既有解析器缺口）；`test_listcomps` 全绿。
  - warnings 边界：`warn_deprecation` 只在 `warnings` 已在 `sys.modules` 时调用 `warnings.warn`（不做惰性 import）；`simplefilter("error")` 之类的警告转异常会被它吞掉。`Lib/warnings.py` 走纯 Python 回退已能工作；Rust `_warnings` 仍是名称级 stub。
  - `array.__iter__` 仍是 `tolist` 快照，且数组模块缺少元素级变异方法；`enumerate.__doc__` 仍为 None；`range_iterator.__setstate__` 未接、大整数 range 仍饱和。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解；`dis.get_instructions` 长表达式野释放待定位。
  - 此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E。
- **实现观测面（如实登记，不是语义缺口）**：`sys.int_info.bits_per_digit=32`；`int.__basicsize__/__itemsize__` 按本实现 32 位 digit 自报 `36/4`（CPython 为 30/4 与 24/4）。官方 `test_long.test___sizeof__` 按 `sys.int_info` 自适应通过；自建语料只断言自洽性。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`__hash__` 抛 `TypeError` 的 set element 包装；更宽的 `test_set`（子类 slots／pickling／压力）；`test_with` 回溯源行／`inspect` AST；`test_grammar` 跨行 f-string；然后 array 惰性迭代与元素级方法、`enumerate.__doc__`、single 模式／`test_compile`／`dis`／`enumerate`／range；warnings 的惰性 import 与 error 过滤器。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1090s）；对拍 **482/482**；完整 `test_int` 52 tests OK（skipped=10）；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝3F/0E；基类／普通子类 set 方法定向通过；`test_listcomps` 全量通过。
- **工具注记**：set 的新方法与临时 set 收集在 `builtin/set/operations.rs`；`set_result_with_type` 按接收者返回 set／frozenset（union／copy／intersection／difference／symmetric 共用）。`intersection`／`difference` 已改为临时 set 路径；`intersection`／`intersection_update` 的不可哈希文案为 `unhashable type`，其余方法走 `set_insert` 的 set element 文案。`set_getattr` 分派 set-only 的 update 方法，`symmetric_difference` 两个族共用；`remove_if_present` 已公开给 update 路径。set 子类相等性在 `executor/values.rs` 用 `hot_subtype_of_any`。`set_insert` 兼管不可哈希与 `key_hash_checked`，构造器／`BUILD_SET`／`SET_UPDATE` 错误路径按借用 vs 自有归还引用。`warn_deprecation` 走 Python `warnings.warn`；`_warnings` 的 Rust 模块仍只有名称；边界是只接已导入、`warn` 内部异常被吞。目标解析的硬关键字校验在 `compile/parser/targets.rs` 与 for 顶层裸名字快路 `compile/parser/statements/compound.rs`。`int()` 的文本／buffer／radix 解析在 `builtin/int_input.rs`；`__int__`／`__index__` 的警告条件看 `type_lookup_owner`。`tools/gen_unicode.py` 同时生成核心 `unicode_printable.rs` 与 `unicode_decimal.rs`。多上下文 `with` 的异常表补项在 `compile/emitter/control/flow.rs`。`int.__new__` 的 `int_dunder_new_native` 已列入 `is_default_new`；`int.__sizeof__` 按本实现 32 位 digit 自报。源码里 WTF-8 解码的 catch-all `Err(_)` 会触发 T-CX-20 棘轮；编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace。
