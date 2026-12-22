<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`d65eb814`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - 零参 `super()`：`__self__` 是类对象且在自身 MRO 中包含定义类时，按该类自己的 MRO 查找（修复普通 `@classmethod` 的 `super().foo()`）；局部类慢路先按 `co_qualname` 的类名在 MRO 中定位定义类，再退回 code 扫描。
  - 绑定方法未知属性转发给底层函数（`m.__isabstractmethod__`、函数自定义属性）。
  - `property.__isabstractmethod__` 改为真正的 `getset_descriptor`：检查 `fget`／`fset`／`fdel`，真值判断异常可传播；属性子类自有类属性优先（修复 `abstractproperty`）。
  - 类型 `__flags__` 按非空 `__abstractmethods__` 置 `TPFLAGS_IS_ABSTRACT`（`inspect.isabstract` 正确）。
  - 编译器：内联推导式异常表深度加入全部已保存目标格（多目标 `for k, v in …` 不再 `StackUnderflow`）；新增语料 `abc_surface.py`（**458/458**）。
- **里程碑**：对拍 **458/458**；`test_abc` **72 tests OK**（上一轮 6F/6E）；`test_property` 22F/4E → **21F/4E**；`test_collections`／`test_subclassinit`／`test_operator`／`test_fractions`／`test_decimal`／`test_abstract_numbers`／`test_pow`／`test_float`／`test_math` 等保持通过；`test_iterlen` 11F/2E、`test_copy` 10F/10E、`test_scope` 4F/6E、`test_property` 21F/4E。
- **已知剩余缺口**：显式两参 `super(type, obj)` 仍未接线；`builtins.enumerate` 仍是函数（非类型，`test_enumerate` 子类／pickle 待补）；`operator.attrgetter`／`itemgetter` 仍是原生 method 形态；`reversed`、dict value/item 迭代器类型级 `__length_hint__` 未注册；`test_property`／`test_copy`／`test_scope`／`test_iterlen` 仍有失败。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **92（23.2%）**、`runtime` 250、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿；`test_iter.py` 为需求级超时（`test_iter_big_range`）。
- **下一批候选**：`test_enumerate.py`（捕获后把 `enumerate` 暴露成类型＋`__new__`／`__reduce__`／子类）、`test_property.py`（余下 21F/4E）、`test_copy.py`（10F/10E）、`test_scope.py`（4F/6E）、`test_iterlen.py`（余下 length_hint／deque 反向）、`test_codeop.py`（3F/2E）、显式两参 `super`。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **458/458**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（本轮 `test_abc` 需清掉对应缓存再跑）；release CLI 可导入 `test.test_math`，自定义 runner 排除资源压力测试 `test_sumprod_stress`。
