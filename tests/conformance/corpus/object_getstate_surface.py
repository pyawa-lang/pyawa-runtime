# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 67：object.__getstate__ 空字典／空实例字典与类型级 set.copy。
import copy


class Empty:
    pass


class Attr:
    pass


class S(set):
    pass


a = Empty().__getstate__() is None
value = Attr()
value.x = 1
b = value.__getstate__() == {"x": 1}
empty_set = S()
attr_set = S([1])
attr_set.x = 1
c = (
    empty_set.__getstate__() is None
    and attr_set.__getstate__() == {"x": 1}
    and set().__getstate__() is None
    and frozenset().__getstate__() is None
)
original = {1, 2}
typed = set.copy(original)
d = typed == original and typed is not original
copied = copy.copy(original)
e = (
    copied == original
    and copied is not original
    and copy.copy(frozenset("ab")) == frozenset("ab")
    and frozenset.copy(frozenset("ab")) == frozenset("ab")
)
