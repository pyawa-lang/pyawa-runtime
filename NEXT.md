<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`0366c628`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `yield from` 的 PEP 380 委托语义补齐：
    - 自定义迭代器首轮 `send(None)` 走 `__next__`，其 `StopIteration.value` 成为 `yield from` 表达式的结果（先前丢成 `None`）。
    - `send`／`throw`／`close` 的属性探测改走**带 `__getattr__` 回退**的共享入口 `attribute_optional_protocol`；`__getattr__` 抛的非 `AttributeError` 异常按参照传播，`AttributeError` 视为没有该属性。
    - 非生成器被委托对象（`yield from range(...)`／自定义迭代器）在 `gen.close()`／`gen.throw(...)` 时按 PEP 380 走它自己的 `close`／`throw`；`throw(GeneratorExit)` 只 close、不调 `throw`；close 查找／调用错误经 `sys.unraisablehook` 报告；close／throw 调用期间外层生成器 `gi_running=True`。
    - 委托链 throw 期间链上各层生成器都标记 running（自委托守卫看到外层正在执行），修复 `test_delegating_generators_claim_to_be_running_with_throw`。
  - `frame.f_lasti` 接入（供 `inspect` 的 `co_positions()` 路径使用；按码元折字节并夹到位置表范围）。
  - 拆出 `executor/yield_from.rs`（委托链／throw-close 路由／unraisable）与 `attribute/protocol.rs`（属性探测）；`take_stop_iteration_value` 提到共享层。
  - 新增 `yield_from_surface.py` 语料（**461/461**）。
- **里程碑**：对拍 **461/461**；`test_yield_from` **43 tests OK**（上一轮 2F/2E）；`test_property`／`test_abc`／`test_iterlen`／`test_pprint`／`test_collections`／`test_operator`／`test_dict`／`test_tuple`／`test_contains` 等保持通过；`test_contextlib` 由 3F/2E 改善为 **3F/0E**（仍未绿）；`test_generators` 4F/1E、`test_frame` 10F/7E、`test_list` 1E。
- **已知剩余缺口**：
  - **多层委托链以非生成器结尾**时的 PEP 380 `throw`／`close` 目前只处理紧邻的「生成器挂起于 `yield from <非生成器>`」这一层；`generator_throw_through_yield_from`／`generator_close_through_yield_from` 链路由仍把异常直接抛到最内层生成器，**未**继续探测最内层生成器所委托的非生成器对象的 `throw`／`close`。（`test_yield_from` 当前覆盖范围全绿，但这是参照会做的更深一层语义。）
  - `unraisablehook` 收到的参数对象目前用 `types.SimpleNamespace` 构造（字段同 `UnraisableHookArgs`），类型名不是参照的 `UnraisableHookArgs`。
  - 显式两参 `super(type, obj)` 未接线；`builtins.enumerate` 仍是函数（非类型）；`operator.attrgetter`／`itemgetter` 仍是原生 method 形态；`deque.__reversed__`／`deque.__setitem__` 等属性面尚未暴露；`property` 精确类型仍借引擎实例字典存 doc/name，`property.__doc__` 类文档仍为空；`test_deque` 仍旧 fatal stack overflow（未定位）；`test_codeop` 3F/2E、`test_copy` 10F/10E、`test_scope` 4F/6E、`test_set`／`test_iter` 仍超时。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **95（23.9%）**、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿；`test_iter.py` 为需求级超时（`test_iter_big_range`）。
- **下一批候选**：`test_codeop.py`（不完整输入分类＋code 对象相等＋SyntaxWarning）、`test_scope.py`、`test_enumerate.py`（暴露 `enumerate` 类型）、显式两参 `super`、深一层非生成器委托。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 945s）；对拍 **461/461**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
