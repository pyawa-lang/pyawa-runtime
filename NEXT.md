<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`0e6e2624`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `compile(..., "single")` 顶层结构校验：空／纯注释、跨源行多条顶层语句、无末尾换行的单行复合语句；`PyCF_ALLOW_INCOMPLETE_INPUT` 下空／行内复合语句归 `_IncompleteInputError`，多语句仍 `SyntaxError`。新增 `compile_interactive_checked` 供 `compile()` 的 `single` 分支使用。
  - 新增 `compile_single_surface.py` 语料（probes a–e，**467/467**）。
- **里程碑**：对拍 **467/467**；`test_bad_single_statement` 1 OK（上一轮 F）；`test_codeop` 9 OK（保持）；Rust `builtin_compile` 2、`compile` 5；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1032s）。`test_compile` 仍因 `TestExpressionStackSize` 15F/1E 与 `PyCF_ONLY_AST` 未实现而红。
- **已知剩余缺口**：
  - single 模式**多行复合语句最后子句用行内体且无末尾换行**仍被接受（如 `if 1: pass\nelse: pass`、`try:\n    pass\nexcept: pass`）；`match` 的行内 case 是另一条口径。需交互式的子句级校验。
  - `str.format` 的 `render_format` 无续点：字段为含用户 `__repr__` 元素的容器时仍只得到首个回调结果；f-string `!a` 对同类容器仍错（ASCII 转义在 worklist 完成后执行）。
  - `complex` 未支持格式化；`test_format` 的 `test_precision` 对 `sys.maxsize+1` 精度触发 Rust `Formatting argument out of range` panic（`format.rs:520`）；另有 locale／负零／common_format／NUL 等既有失败。
  - `test_compile`：`co_stacksize` 仍为保守上界（`DIV-8`）、`TestExpressionStackSize` 过宽上界、`PyCF_ONLY_AST` 未实现。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - 此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、`enumerate` 类型、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：single 子句级校验、`str.format` 容器续点／f-string `!a` 续点、`complex` 格式化与极大精度防护、`test_enumerate`、显式两参 `super`、`test_frame` 的 f_locals 写回、深一层非生成器委托。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1032s）；对拍 **467/467**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
