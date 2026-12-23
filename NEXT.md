<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`db98cc51`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `set_insert` 集中不可哈希检查（`key_hash` 失败后拒绝）；构造器／集合字面量／推导式／解包／`SET_ADD`／`SET_UPDATE` 共用。`set([[]])`、`{[]}`、`frozenset([[]])`、生成器不可哈希元素现在都报 CPython 同文案 `TypeError`。
  - `set_insert` 与 `set_contains` 改用 `key_hash_checked`：用户 `__hash__` 抛 `KeyError` 时原样传播；`TestSet.test_unhashable_element`（list TypeError＋HashError KeyError）通过。
  - 错误路径引用归还：构造器（借用／自有元素、迭代器异常、`empty`）、`BUILD_SET`、`SET_UPDATE`、`SET_ADD`、`set_insert` 线性回退与哈希错误路径；`PYAWA_DANGLING=1` 下构造器语料干净退出。
  - 官方定向测试 `TestSet.test_add`／`test_discard`／`test_update`／`test_remove`／`test_unhashable_element`／`test_hash`／`test_hash_collision_remove_add` 通过；完整 `test_int` 仍 **52 tests OK（skipped=10）**。
  - 语料：新增 `set_constructor_surface.py`（a–u），**481/481**。
- **里程碑**：对拍 **481/481**；完整 `test_int` **52 tests OK（skipped=10）**；`TestSet.test_add`／`test_discard`／`test_update`／`test_remove`／`test_unhashable_element`／`test_hash`／`test_hash_collision_remove_add` 通过；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝3F/0E（仅回溯源行）；`test_listcomps` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1082s）。
- **已知剩余缺口**：
  - **用户 `__hash__` 抛 `TypeError` 的包装**：CPython 会把它改写成 `cannot use '<类型>' as a set element (<原消息>)`；本层目前原样传播原始 `TypeError`（其他异常已按参照传播：HashError 的 `KeyError` 已对齐）。
  - `test_set` 仍非全绿：`difference_update`／`intersection_update`／`symmetric_difference_update` 等未在 `set_getattr` 接线；`test_set`／`test_iter` 仍有超时与既有缺口。
  - `test_with` 54 tests 仍 3F：`testExceptionLocation` 的 InitRaises／EnterRaises／ExitRaises 回溯源行文本为空。嵌套函数 `co_filename` 仍是 `<pyawa-test>`（为避免 `inspect` 走 `ast.parse` 的取舍）；补 `linecache._getline_from_code`／真实源行会同时打开 `inspect.findsource` 的 AST 路径，需先具备足够 AST 解析。
  - `test_grammar` 整文件编译卡在 `SyntaxError: f-string 里跨行的表达式尚未接线`（既有解析器缺口）；`test_listcomps` 全绿。
  - warnings 边界：`executor/runtime::warn_deprecation` 只在 `warnings` 已在 `sys.modules` 时调用 `warnings.warn`（不做惰性 import）；`simplefilter("error")` 之类的警告转异常会被它吞掉。`Lib/warnings.py` 走纯 Python 回退已能工作；Rust `_warnings` 仍是名称级 stub。
  - `array.__iter__` 仍是 `tolist` 快照，且数组模块缺少元素级变异方法；`enumerate.__doc__` 仍为 None；`range_iterator.__setstate__` 未接、大整数 range 仍饱和。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解；`dis.get_instructions` 长表达式野释放待定位。
  - 此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E。
- **实现观测面（如实登记，不是语义缺口）**：`sys.int_info.bits_per_digit=32`；`int.__basicsize__/__itemsize__` 按本实现 32 位 digit 自报 `36/4`（CPython 为 30/4 与 24/4）。官方 `test_long.test___sizeof__` 按 `sys.int_info` 自适应通过；自建语料只断言自洽性。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`__hash__` 抛 `TypeError` 的 set element 包装；`difference_update`／`intersection_update`／`symmetric_difference_update`；`test_with` 回溯源行／`inspect` AST；`test_grammar` 跨行 f-string；然后 array 惰性迭代与元素级方法、`enumerate.__doc__`、single 模式／`test_compile`／`dis`／`enumerate`／range；warnings 的惰性 import 与 error 过滤器。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1082s）；对拍 **481/481**；完整 `test_int` 52 tests OK（skipped=10）；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝3F/0E；`TestSet.test_add`／`test_discard`／`test_update`／`test_remove`／`test_unhashable_element`／`test_hash`／`test_hash_collision_remove_add` 通过；`test_listcomps` 全量通过。
- **工具注记**：`set_insert` 现在兼管不可哈希检查与 `key_hash_checked`（错误路径归还转移引用）；`set_contains` 用 `key_hash_checked` 并在哈希失败后调用 `check_set_element`（允许 set 参数）。构造器／`BUILD_SET`／`SET_UPDATE` 错误路径按 **借用 vs 自有** 区分释放剩余元素，并归还 `empty`／set；构造器的 `advance_iterator` 异常也释放迭代器与已收集元素。`set.remove` 的删除在 `builtin/set/remove.rs`，`set_getattr` 仍按 owner 隔离 set-only 方法。`warn_deprecation` 走 Python `warnings.warn`；`_warnings` 的 Rust 模块仍只有名称；边界是只接已导入、`warn` 内部异常被吞。目标解析的硬关键字校验在 `compile/parser/targets.rs` 与 for 顶层裸名字快路 `compile/parser/statements/compound.rs`。`int()` 的文本／buffer／radix 解析在 `builtin/int_input.rs`；`__int__`／`__index__` 的警告条件看 `type_lookup_owner`。`tools/gen_unicode.py` 同时生成核心 `unicode_printable.rs` 与 `unicode_decimal.rs`。多上下文 `with` 的异常表补项在 `compile/emitter/control/flow.rs`。`int.__new__` 的 `int_dunder_new_native` 已列入 `is_default_new`；`int.__sizeof__` 按本实现 32 位 digit 自报。源码里 WTF-8 解码的 catch-all `Err(_)` 会触发 T-CX-20 棘轮；编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace。
