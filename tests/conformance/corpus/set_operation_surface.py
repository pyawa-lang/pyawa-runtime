# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 60：set／frozenset 的 symmetric_difference／三个 update／结果类型／子类相等性。
class S(set):
    pass


class FS(frozenset):
    pass


class HashTypeError:
    def __hash__(self):
        raise TypeError("boom")


class HashBare:
    def __hash__(self):
        raise TypeError


class Boom(Exception):
    pass


def boom():
    raise Boom
    yield 1


def caught(call):
    try:
        call()
    except Exception as exc:
        return type(exc).__name__ + "|" + str(exc)
    return "ok"


LIST_ERROR = "TypeError|cannot use 'list' as a set element (unhashable type: 'list')"

source = set("abcba")
result = source.symmetric_difference("ccb")
a = result == {"a"} and source == {"a", "b", "c"} and type(result) is set
b = (
    type(frozenset("abcba").symmetric_difference("ccb")) is frozenset
    and frozenset("abcba").symmetric_difference("ccb") == frozenset({"a"})
)
c = (
    set("abcba").symmetric_difference(["c", "d", "c"]) == {"a", "b", "d"}
    and set("abcba").symmetric_difference(("c", "d")) == {"a", "b", "d"}
)
d = caught(lambda: set().symmetric_difference([[]])) == LIST_ERROR
e = caught(lambda: set().symmetric_difference(boom())) == "Boom|"
f = (
    type(frozenset("abc").intersection(["a", "b"])) is frozenset
    and frozenset("abc").intersection(["a", "b"]) == frozenset({"a", "b"})
)
g = (
    type(frozenset("abc").difference(["a"])) is frozenset
    and frozenset("abc").difference(["a"]) == frozenset({"b", "c"})
)
h = (
    S([1]) == S([1])
    and S([1]) == {1}
    and {1} == S([1])
    and FS([1]) == FS([1])
    and FS([1]) == frozenset([1])
    and S([1]) == frozenset([1])
)
i = (
    type(S("abc").symmetric_difference("a")) is set
    and type(FS("abc").symmetric_difference("a")) is frozenset
)
current = S("abc")
current.intersection_update("b")
j = current == {"b"} and type(current) is S
current = set("abcba")
returned = current.intersection_update("bc")
k = returned is None and current == {"b", "c"}
current = set("abcba")
returned = current.intersection_update("bc", "bd")
l = returned is None and current == {"b"}
current = set("abcdef")
returned = current.difference_update("ab", "ef")
m = returned is None and current == {"c", "d"}
current = set("abcba")
returned = current.difference_update()
n = returned is None and current == {"a", "b", "c"}
current = set("abcba")
returned = current.symmetric_difference_update("ccb")
o = returned is None and current == {"a"}
p = (
    caught(lambda: set().difference_update([[]])) == LIST_ERROR
    and caught(lambda: set().intersection_update([[]]))
    == "TypeError|unhashable type: 'list'"
    and caught(lambda: set().symmetric_difference_update([[]])) == LIST_ERROR
)
q = (
    caught(lambda: set().difference_update(boom())) == "Boom|"
    and caught(lambda: set().intersection_update(boom())) == "Boom|"
    and caught(lambda: set().symmetric_difference_update(boom())) == "Boom|"
)
current = set("abc")
returned = current.intersection_update()
r = returned is None and current == {"a", "b", "c"}
s = (
    not any(
        hasattr(frozenset(), name)
        for name in ("difference_update", "intersection_update", "symmetric_difference_update")
    )
    and hasattr(frozenset(), "symmetric_difference")
)

t = caught(lambda: set().intersection([[]])) == "TypeError|unhashable type: 'list'"

u = caught(lambda: HashTypeError() in set()) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
v = caught(lambda: set().add(HashTypeError())) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
w = caught(lambda: set([HashTypeError()])) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
x = caught(lambda: {HashTypeError()}) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
y = caught(lambda: set().intersection([HashTypeError()])) == "TypeError|boom"
z = caught(lambda: set().intersection_update([HashTypeError()])) == "TypeError|boom"
aa = caught(lambda: set().union([HashTypeError()])) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
ab = caught(lambda: set().difference([HashTypeError()])) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
ac = caught(lambda: set().symmetric_difference([HashTypeError()])) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
ad = caught(lambda: set().update([HashTypeError()])) == "TypeError|cannot use 'HashTypeError' as a set element (boom)"
ae = caught(lambda: HashBare() in set()) == "TypeError|cannot use 'HashBare' as a set element ()"
af = caught(lambda: set().intersection([HashBare()])) == "TypeError|"
