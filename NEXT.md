<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`388322eb`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `type.__base__`：按 CPython 的主布局基类（`tp_base`）选择，多继承时不再简单取 `__bases__[0]`（如 `class D(C, dict)` 的 `__base__` 是 `dict`）。
  - with／async with 协议：缺 `__enter__`／`__exit__`／`__aenter__`／`__aexit__` 时由 `AttributeError` 改为参照的 `TypeError`，使用类型 qualname，并补「但支持另一种协议」的提示；`test_with` 错误 7→1（仍 6F/1E），`test_contextlib` 错误 2→0（仍 3F）。
  - 异常构造：`BaseException.__init__` 写 `args`、`OSError.__init__` 保留已有 `args`；`OSError(errno, …)` 经 stdlib `errno` 回调映射到具体子类；`BlockingIOError.characters_written` 落盘；通用属性布局异常子类（`binascii.Error`）的 `__init__` 安全放行；`test_exception_hierarchy` **16 tests OK（skip 1）**。
  - 新增语料 **451/451**（`exception_protocol_surface.py`）。
- **里程碑**：对拍 **451/451**；`test_float` **54 tests（0F/0E/3S）**；`test_math` **87 tests（0F/0E/3S）**；`test_getopt` **9 tests（OK, skipped=1）**；`test_extcall`／`test_genexps`（named-import）通过；`test__opcode` **7 tests OK**；`test_descrtut` **8 tests OK**；`test_exception_hierarchy` **16 tests OK（skipped=1）**。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **85（21.4%）**、`runtime` 257、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。口径注记：后半段切片用 `--timeout 60`；`test_largefile.py`／`test_zipfile64.py` 会杀死调查驱动而按 `timeout` 记；`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿。
- **下一批候选**：`test_contextlib.py`（3F，traceback/异常上下文）、`test_dictcomps.py`（4F/1E，推导式作用域与 traceback 位置）、`test_codeop.py`（3F/2E，语法错误文案）、`test_htmlparser.py`（4F/1E）、`test_with.py`（6F/1E，语法与 traceback）、`test_deque.py`（调查驱动栈溢出）。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **451/451**。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
