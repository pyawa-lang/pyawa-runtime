<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`4de53868`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `round()` 接 `__round__` 协议（未传长度不传参；显式 `None` 也按无参调用）；`pow()` 双参走 `__pow__`/`__rpow__`，三参接协议并给出参照的 `** or pow()` 失败报文；`divmod()` 在数值快路前先问 `__divmod__`／`__rdivmod__`。
  - `int.__int__`／`int.__index__` 进类型字典（支持未绑定调用）；`typing.SupportsInt`／`SupportsIndex` 的 `issubclass` 可用。
  - `format(value, None/non-str)` 按参照报 `format() argument 2 must be str, not X`（`None` 文案为 `None`）。
  - `complex` 加入布局族：`class C(complex)` 与多继承 `RectComplex(Rect, complex)` 可构造、可写实例属性。
  - 类的 `__qualname__`／`__name__` 改名覆盖改存**类型对象旁表**（不进类字典）：不再污染 `enum` 成员判定与 `typing.Protocol` 非方法成员检查；嵌套类 `__qualname__` 取自类命名空间的实际值（`make_class.<locals>.Nested`）。
  - 新增语料 **456/456**（`protocol_surface.py`）。
- **里程碑**：对拍 **456/456**；`test_fractions` **50 tests OK**（上一轮 3F/7E）；`test_decimal`／`test_abstract_numbers`／`test_pow`／`test_tuple`／`test_contains`／`test_timeit`／`test_positional_only_arg`／`test_getopt`／`test_descrtut` 通过；`test_float` **54 tests（0F/0E/3S）**、`test_math` **87 tests（0F/0E/3S）**；`test_scope` 4F/6E（上一轮 5F/6E）；`test_complex` 21F/32E。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **90（22.7%）**、`runtime` 252、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。口径注记：后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 会杀死调查驱动而按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿；`test_iter.py` 为需求级超时（`test_iter_big_range`）。
- **下一批候选**：`test_scope.py`（4F/6E，类/函数作用域与 `locals()`）、`test_codeop.py`（3F/2E，不完整输入/告警/代码对象相等）、`test_contextlib.py`（3F/2E，traceback/异常上下文）、`test_dictcomps.py`（4F/1E，traceback 行文本与赋值文案）、`test_htmlparser.py`（4F/1E，`re.ASCII` 与 fancy-regex 栈溢出）、`test_complex.py`（21F/32E）、`test_int.py`（10F/18E）、`test_operator.py`（1F/13E）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **456/456**。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
