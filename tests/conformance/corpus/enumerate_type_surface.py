# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 51：enumerate 类型化与子类构造；range／大整数 pickle；reversed 参数面与 range 优化。
# 探针只返回标量：对拍 harness 的 Pyawa 侧只渲染 str／int／float／bool／None／bytes。
import pickle
import sys


def error(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__
    return "ok"


class MyEnum(enumerate):
    pass


e = enumerate("abc")
m = MyEnum("abc")
p = pickle.loads(pickle.dumps(enumerate("abc", 5)))
q = pickle.loads(pickle.dumps(MyEnum("abc", 4)))

a = (
    type(e) is enumerate
    and iter(e) is e
    and list(enumerate("abc", 5)) == [(5, "a"), (6, "b"), (7, "c")]
)
b = (
    type(m) is MyEnum
    and iter(m) is m
    and list(m) == [(0, "a"), (1, "b"), (2, "c")]
    and list(MyEnum("abc", 4)) == [(4, "a"), (5, "b"), (6, "c")]
)
c = (
    list(enumerate(iterable=[1, 2], start=7)) == [(7, 1), (8, 2)]
    and list(enumerate("abc", start=sys.maxsize + 1))
    == [
        (sys.maxsize + 1, "a"),
        (sys.maxsize + 2, "b"),
        (sys.maxsize + 3, "c"),
    ]
)
d = (
    type(p) is enumerate
    and list(p) == [(5, "a"), (6, "b"), (7, "c")]
    and type(q) is MyEnum
    and list(q) == [(4, "a"), (5, "b"), (6, "c")]
)

r = range(10, 20, 2)
it = iter(r)
next(it)
r2 = pickle.loads(pickle.dumps(r))
it2 = pickle.loads(pickle.dumps(it))
e_probe = (
    list(r2) == list(r)
    and list(it2) == [12, 14, 16, 18]
    and type(it2) is type(it)
)

big = 2**100 + 3
f = (
    int.from_bytes(big.to_bytes(13, "big"), "big") == big
    and int.from_bytes(big.to_bytes(13, "little"), "little") == big
    and int.from_bytes(big.to_bytes(13, "big", signed=True), "big", signed=True) == big
    and int.from_bytes((-big).to_bytes(13, "big", signed=True), "big", signed=True) == -big
    and big.to_bytes(byteorder="little", length=13) == big.to_bytes(13, "little")
    and pickle.loads(pickle.dumps(big)) == big
    and pickle.loads(pickle.dumps(-big)) == -big
)

g = (
    error(lambda: reversed()) == "TypeError"
    and error(lambda: reversed([], "extra")) == "TypeError"
    and error(lambda: reversed([], a=1)) == "TypeError"
    and type(reversed(range(1))) is type(iter(range(1)))
    and list(reversed(range(5))) == [4, 3, 2, 1, 0]
    and list(reversed(range(1, 17, 5))) == [16, 11, 6, 1]
)

h = enumerate.__doc__ == (
    "Return an enumerate object.\n\n"
    "  iterable\n"
    "    an object supporting iteration\n\n"
    "The enumerate object yields pairs containing a count (from start, which\n"
    "defaults to zero) and a value yielded by the iterable argument.\n\n"
    "enumerate is useful for obtaining an indexed list:\n"
    "    (0, seq[0]), (1, seq[1]), (2, seq[2]), ..."
)
