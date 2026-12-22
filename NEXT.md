<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`0075bab7`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - f-string 容器格式化：`FORMAT_SIMPLE`／`FORMAT_WITH_SPEC` 对容器值置位 repr worklist 挂起；`CONVERT_VALUE` 的 `!s`／`!r` 同样；`format()` 内置的空规格容器路径同样。元素用户 `__repr__` 不再提前消费 `CallCompletion::Text(Format)`。此前 `f"{容器}"`／`format(容器)` 只得到首个元素 repr，`test_pep646_syntax` 1F。
  - `format` 规格解析：width／precision 从 `characters` 收集，不再按字符下标切字节串，修掉非 ASCII 填充（`\u2007<5`／`\u2007<5.1`）panic。
  - 新增 `formatting_surface.py` 语料（probes a–e，**465/465**）。
- **里程碑**：对拍 **465/465**；`test_pep646_syntax` 1 test OK（上一轮 1F）；Rust 定向 `format_spec` 7 OK、`formatting` 5 OK、`repr` 5 OK、`protocol_unified` 5 OK；`test_format` 仍红（见缺口）；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 915s）。
- **已知剩余缺口**：
  - `str.format` 的 `render_format` 无续点：字段为含用户 `__repr__` 元素的容器时仍只得到首个回调结果（本轮只修 f-string／`format()`）。
  - f-string `!a` 对同类容器仍错：ASCII 转义在 worklist 完成后执行，暂未接续点。
  - `complex` 未支持格式化；`test_format` 的 `test_precision` 对 `sys.maxsize+1` 精度触发 Rust `Formatting argument out of range` panic（`format.rs:520`）；另有 locale／负零／common_format／NUL 等既有失败。
  - `test_compile`：`co_stacksize` 保守上界（`DIV-8` 允许值差）、single 模式校验（`test_bad_single_statement`）、`PyCF_ONLY_AST` 未实现。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - 此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_unpack` 既有 `StackUnderflow`、`test_class` 缺 `_testinternalcapi`、`enumerate` 类型、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`str.format` 容器续点／f-string `!a` 续点、`complex` 格式化与极大精度防护、`test_enumerate`、显式两参 `super`、`test_frame` 的 f_locals 写回、深一层非生成器委托。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 915s）；对拍 **465/465**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
