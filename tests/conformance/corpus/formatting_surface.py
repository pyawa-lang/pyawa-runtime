# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 46：f-string／format() 里容器元素走用户 __repr__ 时，repr worklist 必须能挂起续跑；
# 以及 format 规格含非 ASCII 填充字符时，width／precision 不能按字符下标切字节串。
class X:
    def __repr__(self):
        return "X"


class TaggedFormat:
    def __format__(self, spec):
        return "Tagged" + spec


class TupleFormat(tuple):
    def __format__(self, spec):
        return "T" + spec + repr(tuple(self))


items = [X(), X()]
mapping = {"k": X()}
pair = (X(), X())
single = {X()}
nested = ([X()], {"k": (X(),)}, single)

a = (
    f"{items}" == "[X, X]"
    and f"{mapping}" == "{'k': X}"
    and f"{pair}" == "(X, X)"
    and f"{single}" == "{X}"
)
b = (
    f"pre{items}post" == "pre[X, X]post"
    and f"{nested}" == "([X], {'k': (X,)}, {X})"
    and f"{pair!r}" == "(X, X)"
    and f"{pair!s}" == "(X, X)"
)
try:
    format(pair, ">5")
except TypeError:
    bad_spec = True
else:
    bad_spec = False
c = (
    format(items) == "[X, X]"
    and format(pair, "") == "(X, X)"
    and f"{pair:}" == "(X, X)"
    and bad_spec
)
d = (
    f"{TaggedFormat()}" == "Tagged"
    and f"{TaggedFormat():<5}" == "Tagged<5"
    and f"{TupleFormat((1, 2))}" == "T(1, 2)"
)
e = (
    format("abc", "\u2007<5") == "abc\u2007\u2007"
    and format(123, "\u2007<5") == "123\u2007\u2007"
    and format(12.5, "\u2007<6") == "12.5\u2007\u2007"
    and format("abc", "\u2007<5.1") == "a\u2007\u2007\u2007\u2007"
    and format(12.345, "\u2007<8.2f") == "12.35\u2007\u2007\u2007"
)
