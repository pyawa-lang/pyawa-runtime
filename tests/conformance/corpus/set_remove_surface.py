# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 57：set.remove 语义与 set/frozenset 的方法面隔离。
def caught(call):
    try:
        call()
    except Exception as exc:
        return type(exc).__name__ + "|" + str(exc)
    return "ok"


s = set([1, 2, 3])
s.remove(2)
a = s == {1, 3}
b = caught(lambda: set([1]).remove(9)) == "KeyError|9"
c = caught(lambda: set([1]).remove([])) == (
    "TypeError|cannot use 'list' as a set element (unhashable type: 'list')"
)
d = set([frozenset("abc")])
d.remove(set("abc"))
d = d == set()
e = caught(lambda: set([frozenset("abc")]).remove(set())) == "KeyError|set()"
set_only = ("add", "remove", "discard", "pop", "clear", "update")
shared = ("union", "difference", "issubset", "isdisjoint", "intersection", "copy")
f = all(hasattr(set(), name) for name in set_only) and not any(
    hasattr(frozenset(), name) for name in set_only
)
g = all(hasattr(set(), name) and hasattr(frozenset(), name) for name in shared)
h = caught(lambda: set().remove()) == (
    "TypeError|set.remove() takes exactly one argument (0 given)"
)


class SetSub(set):
    pass


class FrozenSub(frozenset):
    pass


i = hasattr(SetSub(), "remove") and not hasattr(FrozenSub(), "remove")
