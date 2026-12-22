<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`211738a6`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `tuple.__contains__` 补进方法面；`tuple` 的 `in` 按参照逐项 `element == item`（顺序、富比较、异常传播），`count`／`index` 改用富比较。
  - `tuple.index` 的 start／end 支持任意大整数（饱和到 i64 边界后归一化）。
  - 构造：`tuple` 拒绝多于 1 个位置实参（`tuple expected at most 1 argument, got N`）；无自定义 `__init__` 时拒绝关键字（`tuple() takes no keyword arguments`）；子类定义 `__init__` 时关键字仍交给 `__init__`。
  - `tuple(t)` 对精确 tuple 返回同一对象；子类 `t * 1` 返回新普通 tuple；`reversed()` 的 `__getitem__` 探测不再泄露绑定方法引用（修复 `reversed` 迭代器环回收）。
  - 新增语料 **455/455**（`tuple_surface.py`）。
- **里程碑**：对拍 **455/455**；`test_tuple` **38 tests OK（skipped=4）**（上一轮 7F/3E）；`test_contains`／`test_timeit`／`test_positional_only_arg`／`test_keywordonlyarg`／`test_getopt`／`test__opcode`／`test_descrtut` 通过；`test_float` **54 tests（0F/0E/3S）**、`test_math` **87 tests（0F/0E/3S）**；`test_list` 仅余子进程能力测试错误（`_posixsubprocess.fork_exec`）。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **89（22.4%）**、`runtime` 253、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。口径注记：后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 会杀死调查驱动而按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿；`test_iter.py` 为需求级超时（`test_iter_big_range`）。
- **下一批候选**：`test_contextlib.py`（3F/2E，traceback/异常上下文）、`test_dictcomps.py`（4F/1E，traceback 行文本与赋值文案）、`test_codeop.py`（3F/2E，语法错误文案／告警／不完整输入）、`test_htmlparser.py`（4F/1E，`re.ASCII` 与 fancy-regex 栈溢出）、`test_fractions.py`（`pow`／`round` 协议）、`test_scope.py`（作用域/闭包）、`test_list.py` 子进程项。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **455/455**。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
