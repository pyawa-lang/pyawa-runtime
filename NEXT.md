<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-22 · 保证层语义兼容 100%）

- **HEAD**：`2ff7ed2f`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮**：修 `__slots__` 属性写快路径——STORE_ATTR 的 IC／形状缓存原先在实例已有属性字典时直写字典、绕过槽检查；类创建时立即标记 `__slots__` 声明，快路径写入前校验槽名。`test_descrtut` **8 个 doctest 通过**，官方 survey 通过数 83→**84**；新增语料 **450/450**。
- **里程碑**：对拍 **450/450**；`test_float` **54 tests（0F/0E/3S）**；`test_math` **87 tests（0F/0E/3S）**；`test_getopt` **9 tests（OK, skipped=1）**；`test_extcall`／`test_genexps`（named-import）通过；`test__opcode` **7 tests OK**；`test_descrtut` **8 tests OK**。
- **官方 survey（报告级）**：**397/397 已跑**：`ok` **84（21.2%）**、`runtime` 258、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译（非语法错）**395/397＝99.5%**。口径注记见 `NEXT` 历史：后半段切片用 `--timeout 60`，`test_largefile.py`／`test_zipfile64.py` 会杀死调查驱动而按 `timeout` 记，`test_math.py` 官方压力测试超时但自定义 runner 87 项全绿。
- **下一批候选**：`test_contextlib.py`（3F/2E）、`test_dictcomps.py`（4F/1E）、`test_exception_hierarchy.py`（2F/2E，OSError errno 映射/`type.__base__`/`BlockingIOError.characters_written`）、`test_codeop.py`（3F/2E）、`test_htmlparser.py`（4F/1E）；`test_deque.py` 为调查驱动栈溢出。
- **已同步**：`Lib/` 804 个文件；判据① import **508/628＝80.9%**。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py`（bytes 字面量转义）与 `test/typinganndata/ann_module695.py`（PEP 695 `*Ts`）待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿；对拍 **450/450**。
- **工具注记**：debug CLI 上 `import test.test_math` 卡住（基线同样卡住），release CLI 可导入；`test_math` 用自定义 unittest 运行 `MathTests`/`FMATests`（排除资源压力测试 `test_sumprod_stress`）：**87 tests、0F/0E/3S**。
