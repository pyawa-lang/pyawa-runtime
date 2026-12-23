# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 58：set 不可哈希参数、set 参数相等查找与 set.update 的 *others。
def caught(call):
    try:
        call()
    except Exception as exc:
        return type(exc).__name__ + "|" + str(exc)
    return "ok"


LIST_ERROR = "TypeError|cannot use 'list' as a set element (unhashable type: 'list')"
SET_ERROR = "TypeError|cannot use 'set' as a set element (unhashable type: 'set')"

a = caught(lambda: [] in set()) == LIST_ERROR
b = caught(lambda: set().add([])) == LIST_ERROR
c = caught(lambda: set().discard([])) == LIST_ERROR
d = caught(lambda: set().update([[]])) == LIST_ERROR
e = caught(lambda: set().add(set())) == SET_ERROR
f = (
    (set() in set([frozenset()]))
    and (lambda s: (s.discard(set()), s == set())[1])(set([frozenset()]))
    and (lambda s: (s.remove(set()), s == set())[1])(set([frozenset()]))
)
s = set()
first = s.update()
second = s.update([1], [2], [3])
g = first is None and second is None and s == {1, 2, 3}
h = caught(lambda: set().add()) == "TypeError|set.add() takes exactly one argument (0 given)"
i = caught(lambda: set().discard()) == "TypeError|set.discard() takes exactly one argument (0 given)"
j = caught(lambda: set().remove()) == "TypeError|set.remove() takes exactly one argument (0 given)"
k = caught(lambda: set().update(1)) == "TypeError|'int' object is not iterable"
s = set()
l = (
    caught(lambda: s.update([1], [[]])) == LIST_ERROR
    and s == {1}
)
s = set()
m = s.add(frozenset()) is None and s == {frozenset()}
s.update([frozenset([1])])
n = s == {frozenset(), frozenset([1])}
