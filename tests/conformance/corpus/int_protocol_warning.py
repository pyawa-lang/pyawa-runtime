# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 57：__int__／__index__ 返回严格 int 子类（含 bool）时的 DeprecationWarning。
import warnings


def capture(call):
    with warnings.catch_warnings(record=True) as log:
        warnings.simplefilter("always")
        try:
            value = call()
            outcome = ("ok", value, type(value).__name__)
        except Exception as exc:
            outcome = ("error", type(exc).__name__, str(exc))
        return (
            outcome,
            [type(item.message).__name__ for item in log],
            [str(item.message) for item in log],
        )


INT_BOOL = (
    "__int__ returned non-int (type bool).  The ability to return an instance of a strict "
    "subclass of int is deprecated, and may be removed in a future version of Python."
)
INDEX_BOOL = (
    "__index__ returned non-int (type bool).  The ability to return an instance of a strict "
    "subclass of int is deprecated, and may be removed in a future version of Python."
)
INDEX_BASE = (
    "__index__ returned non-int (type Base).  The ability to return an instance of a strict "
    "subclass of int is deprecated, and may be removed in a future version of Python."
)


class MyInt(int):
    def __int__(self):
        return 42


class BadInt:
    def __int__(self):
        return True


class BadIndex:
    def __index__(self):
        return True


class BadInt2(int):
    def __int__(self):
        return True


class BadIndex2(int):
    def __index__(self):
        return True


class MySub(int):
    pass


class Base(int):
    pass


class GoodBase:
    def __index__(self):
        return Base(2)


class BadBase:
    def __index__(self):
        return True


a = capture(lambda: int(MyInt(7))) == (("ok", 42, "int"), [], [])
b = capture(lambda: int(BadInt())) == (("ok", 1, "int"), ["DeprecationWarning"], [INT_BOOL])
c = capture(lambda: int(BadIndex())) == (("ok", 1, "int"), ["DeprecationWarning"], [INDEX_BOOL])
d = capture(lambda: int(BadIndex2(7))) == (("ok", 7, "int"), [], [])
e = capture(lambda: int(BadInt2(7))) == (("ok", 1, "int"), ["DeprecationWarning"], [INT_BOOL])
f = capture(lambda: int(MySub(7))) == (("ok", 7, "int"), [], [])
g = capture(lambda: int("10", GoodBase())) == (("ok", 2, "int"), ["DeprecationWarning"], [INDEX_BASE])
h = capture(lambda: int("10", BadBase())) == (
    ("error", "ValueError", "int() base must be >= 2 and <= 36, or 0"),
    ["DeprecationWarning"],
    [INDEX_BOOL],
)
