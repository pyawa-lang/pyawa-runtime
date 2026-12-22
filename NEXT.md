<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`e3559db7`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - 迭代器**类型级 `__length_hint__`** 补齐：`repeat`／`list_reverseiterator`／`reversed`／惰性 `dict_valueiterator`／`dict_itemiterator`／新增的 deque 迭代器；类型注册抽成 `install_iterator_length_hint`（惰性 dict 视图迭代器同一入口）。
  - `list()`／`list.extend`／`bytearray.extend` 迭代前走 `length_hint_precheck`：`__len__`／`__length_hint__` 抛出的非 `TypeError` 原样传播（`BadLen`／`BadLengthHint` 用例）。
  - `set` 迭代器按长度守卫（与参照实测一致：同尺寸 `remove`+`add` 不打断）；`deque` 引入**结构版本** `DequeObject.version`（`append`／`pop`／`rotate`／`extend`／`clear`／`insert`／`remove` 等 +1；单元素 `d[i] = v` 不 +1），迭代器创建时记版本、推进时比对，报 `RuntimeError: deque mutated during iteration`。
  - 新增 `_deque_iterator`／`_deque_reverse_iterator` 类型，`iter(deque)`、`deque.__iter__`、`reversed(deque)` 改用真迭代器（先前是快照列表）；`deque.pop`／`popleft` 等结构变更打断迭代。`list_reverseiterator` 补"列表缩短 ⇒ 永久耗尽"。
  - 拆分 `iter_advance/reversed.rs`（反向／deque 推进分支）以守住单文件 800 行闸门。
  - 新增 `iterator_len_surface.py` 语料（**460/460**）。
- **里程碑**：对拍 **460/460**；`test_iterlen` **22 tests OK**（上一轮 11F/2E）；`test_collections`／`test_dict`／`test_tuple`／`test_contains`／`test_property`／`test_operator` 等保持通过；`test_list` 仍 1E、`test_yield_from` 2F/2E、`test_codeop` 3F/2E、`test_copy` 10F/10E、`test_scope` 4F/6E。
- **已知剩余缺口**：显式两参 `super(type, obj)` 未接线；`builtins.enumerate` 仍是函数（非类型）；`operator.attrgetter`／`itemgetter` 仍是原生 method 形态；`deque.__reversed__`／`deque.__setitem__` 等属性面尚未暴露；`property` 精确类型仍借引擎实例字典存 doc/name，`property.__doc__` 类文档仍为空；`test_deque` 仍旧 fatal stack overflow（未定位）；`test_yield_from` 的 non-generator throw/close PEP 380 路由、`frame.f_lasti` 等缺口仍在；`test_set`／`test_iter` 仍超时。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **94（23.7%）**、`runtime` 248、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿；`test_iter.py` 为需求级超时（`test_iter_big_range`）；`test_set.py` 仍超时（跑到 `test_hash_effectiveness` 附近，见记录）。
- **下一批候选**：`test_yield_from.py`（non-generator `throw`/`close` + `f_lasti` + StopIteration.value）、`test_codeop.py`（不完整输入分类＋code 对象相等＋SyntaxWarning）、`test_scope.py`、`test_enumerate.py`（暴露 `enumerate` 类型）、显式两参 `super`。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 890s）；对拍 **460/460**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（本轮 `test_iterlen`／`test_range` 需清对应缓存再跑）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；deque 同尺寸 `remove`+`add` 与 `d[i] = v` 的迭代行为已按参照实测对齐。
