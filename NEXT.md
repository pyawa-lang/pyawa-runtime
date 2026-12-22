<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`5d0ebd47`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - 作用域语义：`locals()`／`f_locals` 快照解引用 cell 并包含 freevar；类／模块帧返回活命名空间；`eval` 隐式命名空间用解引用后的自由变量；含 freevar 的 code 对象直接 `eval`／`exec` 抛 `TypeError`；本地 cell 未绑定抛 `UnboundLocalError`、自由变量未绑定抛 `NameError`。
  - 符号／闭包分析：嵌套 `global` 声明传播到模块层（`exec` 分离命名空间下 `STORE_GLOBAL`）；嵌套函数自身 `global` 不装进 free 槽；类体自身 `nonlocal` 反馈给外层函数；类体 Namespace 绑定与「方法捕获的自由变量」区分，类体赋值／读取／删除、类体 `nonlocal` 的增删与 `global` 增强赋值、函数里 `global` 的 `for` 目标写全局（单／元组目标）按参照发射。
  - 新增 `scope_runtime_surface.py` 语料（probes a–n，**463/463**）。
- **里程碑**：对拍 **463/463**；`test_scope` **41 tests OK（3 skip）**（上一轮 4F/6E）；`test_frame` 10F/6E（上一轮 10F/7E）；`test_with` 6F/1E；`test_contextlib` 3F/0E；`test_codeop` 9 tests OK；`test_yield_from` 43 OK；`test_property` 31 OK（2 skip）；`cargo test -p pyawa-core --test compile` 5/5。
- **已知剩余缺口**：
  - `f_locals` 仍是**快照**而非写回代理：`test_frame` 的 `TestFrameLocals.test_closure`／`test_proxy_key_stringlikes_*` 等 10F/6E 仍红。
  - 内联推导式目标若占 cell 槽，当前以「cell 数组里暂存裸值」的方式实现；`locals()` 已能正确看到临时值，但推导式体内嵌套闭包捕获该目标时仍可能捕获到外层 cell（结构缺口，未在 `test_scope` 覆盖）。
  - `test_compile` 仍卡在 `x[a:b] += y` 的解析（切片字面量被当普通表达式）；`test_unpack` 仍有既有 `StackUnderflow`；`test_class` 缺 `_testinternalcapi`。
  - 此前缺口继续保留：深一层非生成器委托、`UnraisableHookArgs` 精确类型、显式两参 `super`、`enumerate` 类型、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑（`test_scope` 定向已转绿）。
- **下一批候选**：`test_compile.py` 的 `x[a:b] += y` 语法面、`test_enumerate.py`、显式两参 `super`、`test_frame` 的 f_locals 写回语义、深一层非生成器委托。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 910s）；对拍 **463/463**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（本轮多次踩到，定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
