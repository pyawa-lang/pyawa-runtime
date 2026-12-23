# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 62：frozenset 内部内容哈希、精确 frozenset 构造/copy identity、set 用户 __eq__ 异常。
class FS(frozenset):
    pass


class BadCmp:
    def __hash__(self):
        return 0

    def __eq__(self, other):
        raise RuntimeError


def caught(call):
    try:
        call()
    except Exception as exc:
        return type(exc).__name__ + "|" + str(exc)
    return "ok"


a = (
    len({frozenset("abc"), frozenset("cba")}) == 1
    and len(set(map(frozenset, ["abcdef", "bcd", "bdcb", "fed", "fedccba"]))) == 3
)
b = (
    frozenset("abc") in {frozenset("cba")}
    and frozenset("cba") in frozenset([frozenset("abc")])
)
dictionary = {frozenset("abc"): 42}
c = dictionary[frozenset("cba")] == 42
base = frozenset("abc")
d = frozenset(base) is base
e = base.copy() is base
sub = FS("abc")
f = (
    frozenset(sub) is not sub
    and type(frozenset(sub)) is frozenset
    and FS(base) is not base
    and type(FS(base)) is FS
)
g = sub.copy() is not sub and type(sub.copy()) is frozenset
plain = {1, 2}
h = plain.copy() is not plain and set(plain) is not plain
i = caught(lambda: BadCmp() in {BadCmp()}) == "RuntimeError|"
bad_set = {BadCmp()}
j = (
    caught(lambda: set([BadCmp(), BadCmp()])) == "RuntimeError|"
    and caught(lambda: bad_set.add(BadCmp())) == "RuntimeError|"
    and caught(lambda: bad_set.discard(BadCmp())) == "RuntimeError|"
    and caught(lambda: bad_set.remove(BadCmp())) == "RuntimeError|"
)
k = (
    caught(lambda: set([], 2)) == "TypeError|set expected at most 1 argument, got 2"
    and caught(lambda: frozenset([], 2))
    == "TypeError|frozenset expected at most 1 argument, got 2"
)
