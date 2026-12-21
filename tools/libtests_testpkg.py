# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
"""构建**官方 Lib/test 的合并测试包**（多个官方套件工具共用的运行环境）。

为什么需要它：`libpython3.14-testsuite` 的 deb 数据根只有 `test/` 下的测试文件，
**没有 `test/__init__.py`**；而本仓 `Lib/test/` 是普通包（有 `__init__.py`），
`import test` 会命中仓内包 ⇒ 上游 testsuite 里 `import test.pickletester` 一类
帮助模块解析不到（实测 15 个帮助模块因此被误报 `ModuleNotFoundError`）。

做法：在 `target/libtests_testpkg/test/` 下做一份**只含符号链接的合并树**——
先链接上游 testsuite 的文件，再用本仓 `Lib/test/` 补齐缺失项（`support/`、`__init__.py` 等）。
上游优先（官方套件的版本），本仓只补缺。返回的父目录作为 `PYTHONPATH` 放置。
"""
from __future__ import annotations

import os
import pathlib
import shutil

WORKSPACE = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_REPO_TEST = WORKSPACE / "Lib" / "test"
DEFAULT_OUT_PARENT = WORKSPACE / "target" / "libtests_testpkg"
_SKIP_NAMES = {"__pycache__", "__pyawa__"}


def _link_entries(source: pathlib.Path, destination: pathlib.Path) -> None:
    """把 ``source`` 的直接子项链接到 ``destination``；已存在的不覆盖（上游优先）。"""
    for entry in source.iterdir():
        if entry.name in _SKIP_NAMES or entry.name.endswith(".pyc"):
            continue
        target = destination / entry.name
        if target.exists() or target.is_symlink():
            continue
        os.symlink(entry.resolve(), target, target_is_directory=entry.is_dir())


def ensure_overlay(
    test_dir: pathlib.Path,
    *,
    repo_test: pathlib.Path = DEFAULT_REPO_TEST,
    out_parent: pathlib.Path = DEFAULT_OUT_PARENT,
) -> pathlib.Path:
    """建立（或刷新）合并测试包，返回应放进 ``PYTHONPATH`` 的父目录。

    ``test_dir`` 是上游 testsuite 的 ``test/`` 目录。返回的路径下总有 ``test/``，
    可直接作为 ``PYTHONPATH`` 项；调用方不需要清理（产物在 ``target/`` 下，可重复生成）。
    """
    test_dir = pathlib.Path(test_dir).resolve()
    repo_test = pathlib.Path(repo_test).resolve()
    out_parent = pathlib.Path(out_parent).resolve()
    if not test_dir.is_dir():
        raise FileNotFoundError(f"找不到上游 testsuite 的 test/ 目录：{test_dir}")
    if not repo_test.is_dir():
        raise FileNotFoundError(f"找不到本仓 Lib/test/ 目录：{repo_test}")

    # 只删除本工具自己的派生目录；路径由常量决定，不接受任意调用方输入。
    expected_parent = (WORKSPACE / "target").resolve()
    if out_parent.parent != expected_parent:
        raise ValueError(f"overlay 输出目录必须在 {expected_parent} 下：{out_parent}")
    if out_parent.exists():
        shutil.rmtree(out_parent)
    package = out_parent / "test"
    package.mkdir(parents=True)

    _link_entries(test_dir, package)
    _link_entries(repo_test, package)
    # 没有 `__init__.py` 时 `test` 只会是 namespace package；补一个空文件，保证它是普通包。
    init = package / "__init__.py"
    if not init.exists():
        init.write_text("", encoding="utf-8")
    return out_parent
