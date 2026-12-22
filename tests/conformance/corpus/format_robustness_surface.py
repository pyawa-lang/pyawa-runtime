# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 49：f-string `!a` 的容器 repr worklist 续点（ASCII 转义在挂起恢复后完成），
# 以及 format 规格的宽／精度超 C int 上限时按参照报 ValueError（不再 Rust panic）。
import sys


class X:
    def __repr__(self):
        return "X"


pair = (X(), "\u00e9")
mapping = {"k": X()}
single = {X()}
nested = ([X()], {"k": (X(), "\u00e9")})
a = (
    f"{pair!a}" == "(X, '\\xe9')"
    and f"{mapping!a}" == "{'k': X}"
    and f"{single!a}" == "{X}"
    and f"{nested!a}" == "([X], {'k': (X, '\\xe9')})"
)
b = (
    f"pre{pair!a}post" == "pre(X, '\\xe9')post"
    and f"{pair!a:}" == "(X, '\\xe9')"
    and f"{pair!a:>20}" == "         (X, '\\xe9')"
)
c = (
    repr([X(), X()]) == "[X, X]"
    and str((X(), X())) == "(X, X)"
    and f"{pair}" == "(X, '\u00e9')"
    and f"{pair!r}" == "(X, '\u00e9')"
    and f"{pair!s}" == "(X, '\u00e9')"
)
big = sys.maxsize + 1


def error(value, spec):
    try:
        format(value, spec)
    except Exception as problem:
        return type(problem).__name__ + "|" + str(problem)
    return "ok"


d = (
    error("x", str(big)) == "ValueError|Too many decimal digits in format string"
    and error("x", str(big) + "d") == "ValueError|Too many decimal digits in format string"
    and error(1, str(big) + "d") == "ValueError|Too many decimal digits in format string"
    and error(1.2, "." + str(big) + "f") == "ValueError|Too many decimal digits in format string"
    and error("x", "." + str(big) + "s") == "ValueError|Too many decimal digits in format string"
)
e = (
    format("abc", "<5.2") == "ab   "
    and format(1.2345, ".2f") == "1.23"
    and format(42, "05d") == "00042"
    and format("abc", ">8") == "     abc"
)
