<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`2ebd7784`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - bytes／bytearray 旧式 `%` 完整接线（新 `executor/percent_bytes.rs`）：模板解析、数值、`%b/%s/%a/%r/%c`、映射 bytes 键、星号宽度/精度、bytes 专用错误文案；结果类型回基类（bytes／bytearray）；`bytes.__mod__`／`bytearray.__mod__` 与算术快速路径（用户子类 `__mod__` 优先）。
  - 字符串 `%` 共享缺口：整数精度前补零；大整数 `%x/%X/%o` 接通；解析后 `%` 不再当字面量（`'% %s'` 报 unsupported）；`*` 宽度/精度越界按参照报 `MemoryError`／`OverflowError`。
  - 巨量浮点精度：Rust `format!` 动态精度 `> u16::MAX` 的 panic 用安全上限＋补零处理（`f/e/%/g/无类型`），`%12.*f`（精度 70000／123456）不再崩。
  - Unicode 可打印性：`tools/gen_unicode.py` 生成核心 `unicode_printable.rs`（参照探测 Cc／Cf／Cs／Co／Cn／Zl／Zp／Zs，空格例外）；`repr`、`str.isprintable`、`%a` 共用；补 U+0378 等未分配码点与孤立代理。
  - 语料：新增 `percent_format_surface.py`（a–g）并扩展 `str_isprintable_istitle.py`；对拍 **472/472**。
- **里程碑**：对拍 **472/472**；**`test_format` 18 tests＝0F/0E/2 skip（全绿，2 个 cpython_only）**；`test_str.StrTest.test_isprintable`／`test_repr` 通过（未跑完整 `test_str`）；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 999s）。
- **已知剩余缺口**：
  - 整数格式：`,` 配非十进制类型应报 ValueError（`test_long.LongTest.test__format__` 首个失败）；`test_long.LongTest.test_format` 的 `int(got, 0)` 路径仍有大量既有错误（未定位）；`int.from_bytes` 在 int 子类上返回基类 int（`test_long.LongTest.test_from_bytes`）。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解。
  - `dis.get_instructions` 长表达式野释放（round 45 发现）待定位。
  - `enumerate.__doc__` 仍为 None；`range_iterator.__setstate__` 未接、大整数 range 仍饱和；此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal、`test_copy` 10F/10E、`test_set`／`test_iter` 超时。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：整数 `,` 分组限制、`int.from_bytes` 子类返回、`test_long.LongTest.test_format` 的 `int(got, 0)` 定位；然后 single 模式／`test_compile`／`dis`／`enumerate`／range 等。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 999s）；对拍 **472/472**；`test_format` 18 tests＝0F/0E/2 skip。
- **工具注记**：`tools/gen_unicode.py` 现在同时生成核心 `unicode_printable.rs`；源码里 WTF-8 解码的 catch-all `Err(_)` 会触发 T-CX-20 棘轮，需改写成 `matches!` 或走白名单。编译器修复后旧的 `.pyac` 可能复用（定向 CLI 运行前需清对应缓存）；`run_named_verbose.py` 对 `test_itertools.py` 的 `load_tests` 只跑 doctest（0 tests），该套件改用 survey harness；`sys.unraisablehook` 的参数对象现为 SimpleNamespace（见缺口）。
