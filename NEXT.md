<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`c0cc8a94`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `object.__reduce_ex__` 现在优先调用类型自己覆写的 `__reduce__`（此前只对迭代器/可调用类型查，普通类会忽略 `__reduce__`）；`pickle`／`copy` 的 attrgetter 状态与 `copy` 套件因此改善。
  - 内建序列／字典／集合／范围迭代器补 `__length_hint__`（实例与类型级）；原生 `operator.length_hint` 改为先 `len()` 再 `type(obj).__length_hint__`，处理 `TypeError` 回退、`NotImplemented`、默认值与负数/非整数错误。
  - `enumerate()` 改为**惰性**独立迭代器（`ItStateObject::Enumerate`）：支持任意精度 `start`、不提前消耗内层迭代器，专用推进分支与 GC traverse/clear 接线。
  - 新增语料 **457/457**（`iterator_surface.py`）。
- **里程碑**：对拍 **457/457**；`test_operator` **110 tests OK（skipped=58）**（上一轮 1F/13E）；`test_fractions` **50 tests OK**；`test_decimal`／`test_abstract_numbers`／`test_pow`／`test_tuple`／`test_contains`／`test_timeit`／`test_positional_only_arg`／`test_descrtut` 通过；`test_iterlen` 19F/2E → **11F/2E**；`test_copy` 15F/10E → **10F/10E**；`test_scope` 4F/6E；`test_float` **54 tests（0F/0E/3S）**、`test_math` **87 tests（0F/0E/3S）**。
- **已知剩余缺口（本轮未闭合）**：`builtins.enumerate` 仍是原生函数（内部类型名是 `enumerate`；`class MyEnum(enumerate)` 与 `test_enumerate` 仍失败，需暴露类型并接 `__new__`/pickle）；`operator.attrgetter`／`itemgetter` 仍是原生 method 形态而非类型；`reversed`／`list_reverseiterator` 与 `dict_valueiterator`／`dict_itemiterator` 的类型级 `__length_hint__` 尚未注册；`test_enumerate` 的 pickle 与 `test_iterlen` 的 deque 反向迭代也待补。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **91（22.9%）**、`runtime` 251、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。口径注记：后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 会杀死调查驱动而按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿；`test_iter.py` 为需求级超时（`test_iter_big_range`）。
- **下一批候选**：`test_enumerate.py`（把 `enumerate` 暴露成类型＋`__new__`／`__reduce__`／子类）、`test_iterlen.py`（余下 length_hint、deque 反向、异常传播）、`test_copy.py`（10F/10E）、`test_scope.py`（4F/6E）、`test_codeop.py`（3F/2E）、`test_contextlib.py`（3F/2E）、`test_dictcomps.py`（4F/1E）、`test_htmlparser.py`（4F/1E）、`test_complex.py`（21F/32E）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **457/457**。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
