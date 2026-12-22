<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`6df54900`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `compile()` 诊断：code 对象按可见 `co_*` 字段与递归常量比较；`PyCF_ALLOW_INCOMPLETE_INPUT`／`PyCF_DONT_IMPLY_DEDENT` 的不完整输入分类；`SyntaxWarning`（非法转义、`is` 与字面量比较）发射、嵌套过滤器生效、`simplefilter('error', SyntaxWarning)` 转成 `SyntaxError`。
  - 编译器修复：`return` 同时跨 `with`／`except` 时按词法嵌套顺序发 `__exit__`／`POP_EXCEPT`；循环体最后一条无 `else` 的 `if` 条件里 `or` 的真极性跳转（修复 `_py_warnings` 过滤器循环与 warning 重复）。
  - 新增 `compile_control_surface.py` 语料（probes a–j，**462/462**）。
- **里程碑**：对拍 **462/462**；`test_codeop` **9 tests OK**（上一轮 3F/2E）；`test_yield_from` 43 OK；`test_property` 31 OK（2 skip）；`test_contextlib` 3F/0E；`test_with` 6F/1E；`test_compile` 在已知 `x[a:b] += y` 语法缺口处中止；`test_syntax` 1F（赋值 `None` 等已知检查）。
- **已知剩余缺口**：
  - 不完整输入分类是面向 `codeop` 的启发式；只给 `PyCF_ALLOW_INCOMPLETE_INPUT` 的差异、`eval` 包装下其他不完整表达式、更多 CPython 诊断形态未覆盖。
  - `SyntaxWarning` 扫描目前只覆盖 `str`／`bytes` 非法转义与相邻字面量 `is`；f-string 内部、括号包裹的字面量、`warnings` 未导入时的懒加载未做。
  - code 对象比较用 `positions` 代 `co_linetable` 等内部字段；`return` 清理只覆盖 `with`／`except` 交叉，与 `finally` 的更复杂交错仍未解。
  - 此前缺口继续保留：深一层非生成器委托、`UnraisableHookArgs` 精确类型、显式两参 `super`、`enumerate` 类型、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_scope` 4F/6E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`test_scope.py`、`test_compile.py` 的 `x[a:b] += y` 语法面、`test_enumerate.py`、显式两参 `super`、深一层非生成器委托。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 924s）；对拍 **462/462**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
