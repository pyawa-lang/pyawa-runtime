<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`57eeea20`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `enumerate` 升为真正类型对象：`type(enumerate(...)) is enumerate`、关键字构造、`__new__` 收 class＋关键字、`__iter__`／`__next__`／`__reduce__` 进类型字典；`class E(enumerate)` 继承 `ItStateObject` 布局（`BUILTIN_LAYOUT_FAMILIES` 增补 `enumerate`）。
  - 配套的 `range_iterator` pickle 重建成剩余 `range` 对象（不再展开 1 万项列表）；`range.__reduce__` 可 pickle；`int.to_bytes` 支持任意精度／`signed=True`／关键字与默认值。
  - `reversed` 校验参数与关键字，`reversed(range)` 交回 `range_iterator`。
  - 新增 `enumerate_type_surface.py`（probes a–g，**470/470**）。
- **里程碑**：对拍 **470/470**；`test_enumerate` 92 tests＝**OK（14 skip，全 cpython_only）**（1.44s）；`test_long.LongTest.test_to_bytes` OK；`test_iter` 57 tests＝4F/2 skip（失败内容是 traceback 定位×3 与 `builtins.iter` 变更后的 str 迭代器 reduce，均不涉及本轮改动）；`test_range` 仍受大整数 range（饱和）与 `range_iterator.__setstate__` 未接限制；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1138s）。
- **已知剩余缺口**：
  - `complex.__format__` 未接线（`test_format` 的 `test_better_error_message_format` 仍卡在 complex、`test_non_ascii`／`test_precision` 的 complex 断言）；
  - `test_format` 其余既有失败：bytes/bytearray、common_format、negative_zero（`z` 标志）、locale、specifier_z_error、str_format（`%r` 非 ASCII）。
  - `str.format` 的 `render_format` 无续点（字段为含用户 `__repr__` 元素的容器时仍只得到首个回调结果）。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - `enumerate.__doc__` 仍为 None（参照为文本；`test_enumerate` 只访问不校验）。
  - `int.from_bytes` 在 int 子类上返回基类 int（`test_long.LongTest.test_from_bytes` 仍 FAIL）；`range_iterator.__setstate__` 未接、大整数 range 仍饱和（`test_range` 现有失败族）。
  - 此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`complex.__format__`、`test_format` 其余族、`int.from_bytes` 子类返回／`range_iterator.__setstate__`、single 子句级校验、显式两参 `super`、`test_frame` 的 f_locals 写回。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 1138s）；对拍 **470/470**；`test_enumerate` 92 tests 全通过（14 个 cpython_only skip）。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
