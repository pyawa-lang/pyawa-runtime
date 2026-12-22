<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`ea455fb5`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - 空目标赋值：`() = ()`／`[] = ()` 不再命中等长元组窥孔发 `SWAP 0`（栈上无值 ⇒ `StackUnderflow`），改走值＋`UNPACK_SEQUENCE 0`。
  - `UNPACK_SEQUENCE` 语义：精确 `tuple`／`list`／`dict` 的长度失配报文带 `, got N`；其余对象至多消费 `N+1` 项，迭代器余量、无 `got` 的 too-many 报文与自定义 `__getitem__` 不再死循环一致。
  - >255 项目标：`UNPACK_SEQUENCE` 补 `EXTENDED_ARG` 前缀；`stack_bound` 改用仓库 `Decoder` 折叠前缀（先前 400 项目标被按 144 估 ⇒ `co_stacksize` 296 ⇒ 运行时 `StackOverflow`）。
  - 新增 `unpack_sequence_surface.py` 语料（probes a–f，**466/466**）。
- **里程碑**：对拍 **466/466**；`test_unpack` doctest 1 OK＋`TestCornerCases` 1 OK（上一轮 `StackUnderflow`）；`test_unpack_ex` doctest 1 OK；Rust `containers` 12、`compile` 5；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 948s）。
- **已知剩余缺口**：
  - `str.format` 的 `render_format` 无续点：字段为含用户 `__repr__` 元素的容器时仍只得到首个回调结果；f-string `!a` 对同类容器仍错（ASCII 转义在 worklist 完成后执行）。
  - `complex` 未支持格式化；`test_format` 的 `test_precision` 对 `sys.maxsize+1` 精度触发 Rust `Formatting argument out of range` panic（`format.rs:520`）；另有 locale／负零／common_format／NUL 等既有失败。
  - `test_compile`：`co_stacksize` 仍为保守上界（`DIV-8`；本轮已正确折叠 `EXTENDED_ARG`，但 `TestExpressionStackSize` 的过宽上界仍在）、single 模式校验（`test_bad_single_statement`）、`PyCF_ONLY_AST` 未实现。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - 此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、`enumerate` 类型、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`str.format` 容器续点／f-string `!a` 续点、`complex` 格式化与极大精度防护、`test_compile` 的 single 模式校验、`test_enumerate`、显式两参 `super`、`test_frame` 的 f_locals 写回、深一层非生成器委托。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 948s）；对拍 **466/466**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
