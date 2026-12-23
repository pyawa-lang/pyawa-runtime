# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 59：set／frozenset 构造器、字面量／推导式／解包、生成器与用户 __hash__ 异常路径。
class Boom(Exception):
    pass


class HashError:
    def __hash__(self):
        raise KeyError("error")


def boom():
    raise Boom
    yield 1


def boom_after():
    yield 1
    raise Boom


def caught(call):
    try:
        call()
    except Exception as exc:
        return type(exc).__name__ + "|" + str(exc)
    return "ok"


LIST_ERROR = "TypeError|cannot use 'list' as a set element (unhashable type: 'list')"
SET_ERROR = "TypeError|cannot use 'set' as a set element (unhashable type: 'set')"

a = caught(lambda: set([[]])) == LIST_ERROR
b = caught(lambda: set([set()])) == SET_ERROR
c = caught(lambda: frozenset([[]])) == LIST_ERROR
d = caught(lambda: set(x for x in [[1]])) == LIST_ERROR
e = caught(lambda: frozenset(x for x in [[1]])) == LIST_ERROR
f = caught(lambda: eval("{[]}")) == LIST_ERROR
g = caught(lambda: eval("{x for x in [[1]]}")) == LIST_ERROR
h = caught(lambda: eval("{*[[]]}")) == LIST_ERROR
i = (
    caught(lambda: set(boom())) == "Boom|"
    and caught(lambda: frozenset(boom())) == "Boom|"
)
j = (
    caught(lambda: set(boom_after())) == "Boom|"
    and caught(lambda: frozenset(boom_after())) == "Boom|"
)
k = set([1, 2, 2]) == {1, 2}
l = frozenset([1, 2, 2]) == frozenset({1, 2})
m = (
    eval("{*[1, 2]}") == {1, 2}
    and eval("{1, 2, *[2, 3]}") == {1, 2, 3}
)

HASH_ERROR = "KeyError|'error'"
n = caught(lambda: HashError() in set()) == HASH_ERROR
o = caught(lambda: set().add(HashError())) == HASH_ERROR
p = caught(lambda: set().discard(HashError())) == HASH_ERROR
q = caught(lambda: set().remove(HashError())) == HASH_ERROR
r = caught(lambda: set([HashError()])) == HASH_ERROR
s = caught(lambda: eval("{HashError()}")) == HASH_ERROR
t = caught(lambda: set().update([HashError()])) == HASH_ERROR
u = caught(lambda: set(x for x in [HashError()])) == HASH_ERROR
