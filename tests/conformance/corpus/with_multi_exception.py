# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 56：多上下文管理器 with 的清理顺序与异常抑制（body 异常、内层正常 __exit__ 抛错）。
events = []


class Suppress:
    def __enter__(self):
        events.append(("enter", "suppress"))
        return self

    def __exit__(self, kind, value, traceback):
        events.append(("exit", "suppress", kind.__name__ if kind else None))
        return True


class Log:
    def __init__(self, name):
        self.name = name

    def __enter__(self):
        events.append(("enter", self.name))
        return self

    def __exit__(self, kind, value, traceback):
        events.append(("exit", self.name, kind.__name__ if kind else None))
        return False


class ExitRaises:
    def __enter__(self):
        events.append(("enter", "raises"))
        return self

    def __exit__(self, kind, value, traceback):
        events.append(("exit", "raises", kind.__name__ if kind else None))
        raise RuntimeError("exit")


try:
    with (Suppress(), Log("inner")):
        raise ValueError("x")
    a = events == [
        ("enter", "suppress"),
        ("enter", "inner"),
        ("exit", "inner", "ValueError"),
        ("exit", "suppress", "ValueError"),
    ]
except ValueError:
    a = False
events.clear()
try:
    with (Log("outer"), Suppress()):
        raise ValueError("x")
    b = events == [
        ("enter", "outer"),
        ("enter", "suppress"),
        ("exit", "suppress", "ValueError"),
        ("exit", "outer", None),
    ]
except ValueError:
    b = False
events.clear()
try:
    with (Log("outer"), Log("inner")):
        raise ValueError("x")
    c = False
except ValueError:
    c = events == [
        ("enter", "outer"),
        ("enter", "inner"),
        ("exit", "inner", "ValueError"),
        ("exit", "outer", "ValueError"),
    ]
events.clear()
try:
    with (Log("outer"), Log("inner")):
        pass
    d = events == [
        ("enter", "outer"),
        ("enter", "inner"),
        ("exit", "inner", None),
        ("exit", "outer", None),
    ]
except Exception:
    d = False
events.clear()
try:
    with (Suppress(), Log("inner")):
        pass
    e = events == [
        ("enter", "suppress"),
        ("enter", "inner"),
        ("exit", "inner", None),
        ("exit", "suppress", None),
    ]
except Exception:
    e = False
events.clear()
try:
    with (Suppress(), ExitRaises()):
        pass
    f = events == [
        ("enter", "suppress"),
        ("enter", "raises"),
        ("exit", "raises", None),
        ("exit", "suppress", "RuntimeError"),
    ]
except RuntimeError:
    f = False
