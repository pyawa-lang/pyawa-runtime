<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`1b578946`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - 增强赋值的**动态切片键**：`x[a:b] += v` 走 `BINARY_SLICE`＋`STORE_SLICE`，`x[a:b:c] += v` 走 `BUILD_SLICE 3`＋`BINARY_OP []`＋`STORE_SUBSCR`；普通下标／属性目标路径保持原样。先前切片字面量被当普通表达式 ⇒ `test_compile.py` 第 1474 行解析中止。
  - 拆出 `stmt_aug_slice.rs`（下标增强赋值发射）；补 `augmented_slice_surface.py` 语料（probes a–d，**464/464**）。
- **里程碑**：对拍 **464/464**；`test_augassign` 7 OK；`test_scope` 41 OK（3 skip）；`test_codeop` 9 OK；`test_yield_from` 43 OK；`test_property` 31 OK（2 skip）；`test_frame` 10F/6E；`test_with` 6F/1E；`test_contextlib` 3F/0E；`cargo test -p pyawa-core --test compile` 5/5（字节码夹具）。`test_compile` 已越过切片解析，现进入运行期：`TestExpressionStackSize` 15F/1E、`test_bad_single_statement` F，随后在 `test_compile_ast`（`PyCF_ONLY_AST` 未实现）中止。
- **已知剩余缺口**：
  - `test_compile`：`co_stacksize` 仍是保守上界（`DIV-8` 允许值差，但上游 `TestExpressionStackSize` 要求更紧的上界）；single 模式的多语句／无换行内联复合语句校验未做（`test_bad_single_statement`）；`PyCF_ONLY_AST` 未实现（`test_compile_ast`）。
  - 本轮探针意外发现 `dis.get_instructions` 在长表达式 code object 上触发野释放（`_get_instructions_bytes`），待定位；普通 `dis.dis` 目前可用。
  - `f_locals` 写回代理、内联推导式 cell 目标下嵌套闭包捕获、`test_unpack` 既有 `StackUnderflow`、`test_class` 缺 `_testinternalcapi`、`test_compile` 源码位置测试缺 `_testinternalcapi` 跳过。
  - 此前缺口继续保留：深一层非生成器委托、`UnraisableHookArgs` 精确类型、显式两参 `super`、`enumerate` 类型、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：`test_compile` 的 single 模式校验／栈深度上界、`test_enumerate.py`、显式两参 `super`、`test_frame` 的 f_locals 写回语义、深一层非生成器委托。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 978s）；对拍 **464/464**。
- **工具注记**：编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
