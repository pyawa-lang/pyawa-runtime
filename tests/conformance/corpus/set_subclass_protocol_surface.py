# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 65：set/frozenset 子类比较与容器子类自定义 __hash__（含 list/dict/bytearray/frozenset）。
class RS(set):
    pass


class H(set):
    def __hash__(self):
        return 7


class HS(set):
    pass


class L(list):
    def __hash__(self):
        return 13


class D(dict):
    def __hash__(self):
        return 17


class B(bytearray):
    def __hash__(self):
        return 23


class F(frozenset):
    pass


class FH(frozenset):
    def __hash__(self):
        return 19


def caught(call):
    try:
        call()
    except Exception as exc:
        return type(exc).__name__ + "|" + str(exc)
    return "ok"


left = RS("ab")
right = RS("abcde")
third = RS("def")
a = (
    left < right
    and left <= right
    and right <= right
    and right > left
    and right >= left
    and not (right < third)
    and not (right > third)
)
h = H([1, 2])
box = set()
box.add(h)
first = hash(h) == 7 and h in box and len(box) == 1
box.remove(h)
second = not box
box.add(h)
box.discard(h)
b = first and second and not box
c = (
    caught(lambda: hash(HS())) == "TypeError|unhashable type: 'HS'"
    and caught(lambda: set().add(HS()))
    == "TypeError|cannot use 'HS' as a set element (unhashable type: 'HS')"
)
l = L([1, 2])
box = {l}
d = hash(l) == 13 and l in box and len(box) == 1
dd = D(a=1)
box = {dd}
e = hash(dd) == 17 and dd in box and len(box) == 1
bb = B(b"ab")
box = {bb}
f = hash(bb) == 23 and bb in box and len(box) == 1
g = hash(FH("abc")) == 19 and hash(F("abc")) == hash(frozenset("abc"))
fh = FH("abc")
box = {fh}
i = hash(fh) == 19 and fh in box and len(box) == 1
