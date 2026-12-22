<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`629a02ee`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `property` 构造改为 CPython 同形：`property.__new__` 只分配空壳，`property.__init__` 接受位置／关键字 `fget`／`fset`／`fdel`／`doc`，实现 `getter_doc` 状态与子类 `__slots__` 下 doc 写入的保留／抛错规则。
  - `property.__name__` 走真实 getset 描述符（回退 `fget.__name__`、错误传播），`__set_name__` 写入 native name；`property.getter/setter/deleter` 按 CPython `property_copy` 规则复制 doc／保持旧访问器／拷贝名字，并改为通过 `type(old)` 构造新对象（尊重子类 `__new__`）。
  - 描述符错误文案改用 property 名与接收者类型 qualname（不再用 MRO 扫描名字）；新增 `property_surface.py` 语料（**459/459**）。
  - 拆分 `builtin/property_meta.rs` 承载构造／拷贝／命名／错误显示，`property.rs` 保留槽位与描述符协议。
- **里程碑**：对拍 **459/459**；`test_property` **31 tests OK（skipped=2）**（上一轮 21F/4E）；`test_pprint`／`test_abc`／`test_collections`／`test_subclassinit`／`test_operator`／`test_fractions`／`test_decimal`／`test_abstract_numbers`／`test_pow`／`test_float`／`test_math` 等保持通过；`test_iterlen` 11F/2E、`test_copy` 10F/10E、`test_scope` 4F/6E。
- **已知剩余缺口**：显式两参 `super(type, obj)` 仍未接线；`builtins.enumerate` 仍是函数（非类型，`test_enumerate` 子类／pickle 待补）；`operator.attrgetter`／`itemgetter` 仍是原生 method 形态；`reversed`、dict value/item 与 `repeat` 的类型级 `__length_hint__` 未注册；`property` 精确类型仍借引擎实例字典存 doc/name（CPython exact property 无 `__dict__`），`property.__doc__` 类文档仍为空；`test_iterlen`／`test_copy`／`test_scope`／`test_codeop` 仍有失败。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **93（23.4%）**、`runtime` 249、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿；`test_iter.py` 为需求级超时（`test_iter_big_range`）。
- **下一批候选**：`test_iterlen.py`（余下 length_hint／deque 反向／集合变更检测）、`test_copy.py`（10F/10E）、`test_scope.py`（4F/6E）、`test_codeop.py`（3F/2E，code 对象相等／不完整输入／SyntaxWarning）、`test_enumerate.py`（暴露 `enumerate` 类型＋`__new__`／`__reduce__`／子类）、显式两参 `super`。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **459/459**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（本轮 `test_property` 需清掉对应缓存再跑）；release CLI 可导入 `test.test_math`，自定义 runner 排除资源压力测试 `test_sumprod_stress`。
