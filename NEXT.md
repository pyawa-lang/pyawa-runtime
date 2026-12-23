<!--
SPDX-FileCopyrightText: 2026 baitang-bt
SPDX-FileCopyrightText: 2026 hyhpdyr
SPDX-License-Identifier: MIT OR Apache-2.0
-->
# NEXT（2026-12-23 · 保证层语义兼容 100%）

- **HEAD**：`f5fd6234`（上一笔）
- **目标**：把「声明应该兼容」的保证层（单线程、纯 Python、已声明 C 模块面）语义兼容推向 100%。
- **测量口径**：官方 `Lib/test` 397 顶层 `test_*.py`，用 `tools/libtests_testpkg.py` 合并测试包运行；与 CPython 3.14.4 同环境对拍，区分通过／同条件 skip／在册差异／新差异。`Lib/test` 体检只作报告、不作判据（`CM-15`）。
- **本轮（合并批）**：
  - `_weakref.proxy` 改为真实代理类型 `ProxyType`（复用 WeakRefObject 布局、弱持目标）：`_weakref.proxy` 返回代理、`ProxyType`/`CallableProxyType` 指向它、无回调复用、回调支持；`str` 转发目标、`repr` 为 `<weakproxy at 0x…; to '…' at 0x…>`/`dead`；`getattr` 转发、调用转发、`__setattr__`/`__delattr__` 转发目标同名方法；`__class__` 返目标类型；`isinstance` 同时认代理类型与目标类型；`__hash__ = None` 不可哈希；特殊方法转发目标（`__eq__`/`__iter__`/`__next__`/`__dir__`/`__bytes__`/数值运算等）；死代理的属性读写删/str 抛 ReferenceError。
  - `test_set` 的 `test_weakref`（TestSet/TestSetSubclass）通过，两个类降为 **1F/0E**（仅剩 test_do_not_rehash_dict_keys）；`test_copy` 仍 81 tests＝**0F/1E**（仅 test_namedtuple）。
  - `test_weakref` 的 proxy 专项（ReferencesTestCase）16 项：**12 通过、1 skip（test_proxy_repr，support.cpython_only）、3 失败**（test_proxy_unicode 的 bytes 部分、test_proxy_div、test_proxy_matmul）。目标对象自身的 `o // 5`/`o @ 5` 正常，失败点是引擎的 `bytes()`/二元数值协议未对内建 proxy 类型的 `__bytes__`/`__floordiv__`/`__matmul__` 等做分派；test_proxy_unicode 的 `dir(proxy)` 部分已过。
  - 语料：新增 `weakref_proxy_surface.py`（a–m），**493/493**（自建 278）。
- **里程碑**：对拍 **493/493**；`TestSet` 54 tests＝**1F/0E**、`TestSetSubclass` 55 tests＝**1F/0E**；`test_copy` 81 tests＝**0F/1E**（仅 test_namedtuple）；`test_weakref` proxy 专项 16 项＝12 通过/1 skip/3 失败；四类 copy／deepcopy／pickling／iterator_pickling 通过；`test_listcomps` 通过；完整 `test_int` 52 tests OK（skipped=10）；`test_enumerate` 92 tests OK（skipped=14）；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝**3F/0E**；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 942s）。
- **已知剩余缺口**：
  - `test_set` 的 `test_do_not_rehash_dict_keys`：`dict.fromkeys` 对 int 子类未调自定义 `__hash__`（首断言 0!=10），以及 CPython 的 dict 缓存哈希供 set 构造/difference 复用尚未接入；`TestFrozenSet`/`TestFrozenSetSubclass` 未完整复跑。
  - `test_copy` 81 tests 仍 0F/1E：`TestReplace.test_namedtuple`（typing.NamedTuple 链路：PEP 560 元类重算＋annotationlib `_Stringifier`／`__class__`；FunctionType 已在 round 70 落地；补实例 `__class__` 赋值后该路径出现巨型内存分配 abort）。
  - `weakref.proxy` 仍差引擎侧三项：`test_proxy_unicode` 的 `bytes(proxy)`（`__bytes__` 分派）、`test_proxy_div`、`test_proxy_matmul`（内建 proxy 类型的数值协议）；目标对象自身正常。`test_weakref` 全文件另有 `libreftest`（`super().__call__` 缺口）及未解的参照语义；`test_proxy_repr` 因 `support.cpython_only` 被 skip（语料已覆盖 repr 格式）。
  - `dict_init_native` 的错误路径（非 2 元组、非可迭代、dict_put 失败等）尚未归还部分物化项；本轮只收成功路径。
  - `test_with` 54 tests 仍 3F：`testExceptionLocation` 的 InitRaises／EnterRaises／ExitRaises 回溯源行文本为空。嵌套函数 `co_filename` 仍是 `<pyawa-test>`（为避免 `inspect` 走 `ast.parse` 的取舍）。
  - `test_grammar` 整文件编译卡在 `SyntaxError: f-string 里跨行的表达式尚未接线`（既有解析器缺口）；`test_listcomps` 全绿。
  - warnings 边界：`warn_deprecation` 只在 `warnings` 已在 `sys.modules` 时调用 `warnings.warn`（不做惰性 import）；`simplefilter("error")` 之类的警告转异常会被它吞掉。`Lib/warnings.py` 走纯 Python 回退已能工作；Rust `_warnings` 仍是名称级 stub。
  - `array.__iter__` 仍是 `tolist` 快照，且数组模块缺少元素级变异方法；`range_iterator.__setstate__` 未接、大整数 range 仍饱和。
  - single 模式多行复合语句最后子句用行内体且无末尾换行仍被接受；`test_compile` 的 `co_stacksize`（DIV-8）／`TestExpressionStackSize`／`PyCF_ONLY_AST` 未解；`dis.get_instructions` 长表达式野释放待定位。
  - 此前缺口继续保留：`f_locals` 写回、内联推导式 cell 目标嵌套闭包、`test_class` 缺 `_testinternalcapi`、显式两参 `super`、深一层非生成器委托、`operator.attrgetter`／`itemgetter`、deque 属性、property 精确类型、`test_deque` fatal；类型级 set 方法目前只装了 `copy`；`test_pickle` 整文件仍缺 `resource` 模块。
- **实现观测面（如实登记，不是语义缺口）**：`sys.int_info.bits_per_digit=32`；`int.__basicsize__/__itemsize__` 按本实现 32 位 digit 自报 `36/4`（CPython 为 30/4 与 24/4）。官方 `test_long.test___sizeof__` 按 `sys.int_info` 自适应通过；自建语料只断言自洽性。
- **官方 survey（报告级，上轮实测）**：397/397 已跑；`ok` 95（23.9%）、`runtime` 247、`unimplemented` 42、`timeout` 11、`syntax` 2；可编译 395/397＝99.5%。本轮未重跑。
- **下一批候选**：proxy 的 `bytes()`/数值协议分派（收 test_proxy_unicode/div/matmul）、`test_do_not_rehash_dict_keys`（int 子类自定义哈希＋dict 哈希缓存）、typing.NamedTuple 链路（PEP 560 + annotationlib `_Stringifier`／`__class__`，先查巨型分配）、`dict_init` 错误路径物化项归还、类型级 set 方法（add／discard／update 等）、int／str／float／tuple 子类自定义哈希与 HashCountingInt／dict 哈希计数；`test_with` 回溯源行／`inspect` AST；`test_grammar` 跨行 f-string；然后 array 惰性迭代与元素级方法、`range_iterator.__setstate__`／大整数 range、single 模式／`test_compile`／`dis`；warnings 的惰性 import 与 error 过滤器。
- **已同步**：`Lib/` 804 个文件；判据① import 508/628＝80.9%。
- **剩余 .py**：`ctypes/` 6 个（`CM-17` 未提供）；`plistlib.py` 与 `test/typinganndata/ann_module695.py` 待编译器。
- **验证**：`lib_compile` 全量通过；`check.py` 20/20；`slowcheck --release` 十二项全绿（墙钟 942s）；对拍 **493/493**；完整 `test_int` 52 tests OK（skipped=10）；完整 `test_enumerate` 92 tests OK（skipped=14）；`test_long.LongTest` 47 tests OK（skipped=7）；`test_format` 18 tests OK（skipped=2）；`test_with` 54 tests＝3F/0E；`TestSet` 54 tests＝1F/0E；`TestSetSubclass` 55 tests＝1F/0E；`test_copy` 81 tests＝0F/1E；`test_weakref` proxy 专项 16 项＝12 通过/1 skip/3 失败（非本轮强制项）；`test_listcomps` 通过；四类 copy／deepcopy／pickling／iterator_pickling、set/frozenset 子类比较与自定义哈希、set.__init__／构造器关键字／递归 repr／frozenset 构造／copy identity／set-of-frozensets／dict key／contains／badcmp、getstate／类型级 set.copy、getnewargs／getstate／list／dict／tuple 子类、bytearray.copy、protocol 0／1 pickle、bound method 相等性与 deepcopy 绑定、types.FunctionType 构造、dict 构造器引用归还、weakref.proxy 类型/类/isinstance/属性读写删/相等/不可哈希/复用/回调/repr/死亡语义定向通过。
- **工具注记**：`weakref.proxy` 的 ProxyType 在 `instance/bootstrap/builtins.rs` 创建（复用 WeakRefObject 布局），核心函数在 `builtin_objects/callables/proxy.rs`；`_weakref` 模块（`pyawa-stdlib/src/weakref_module.rs`）安装 `__setattr__`/`__delattr__`、特殊方法转发与 `__hash__ = None`；死代理检查在 `executor/attribute/lookup.rs`、`instance/state.rs`、`executor/protocol/helpers.rs`；`isinstance` 目标匹配在 `builtins_module/conversions.rs`；新增语料 `weakref_proxy_surface.py`（a–m）。
