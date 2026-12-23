# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 72：weakref.proxy 真实代理类型：__class__/isinstance、属性读写删、相等、不可哈希、复用/回调、repr、死亡语义。
import gc
import weakref


class C:
    def __init__(self, value=0):
        self.value = value

    def __str__(self):
        return "C:%d" % self.value

    def __eq__(self, other):
        return isinstance(other, C) and self.value == other.value


obj = C(3)
p = weakref.proxy(obj)
a = (
    type(p) is weakref.ProxyType
    and p.__class__ is C
    and isinstance(p, C)
    and str(p) == "C:3"
)

p.value = 5
b = obj.value == 5 and p.value == 5

del p.value
c_attr = hasattr(obj, "value")
p_attr = hasattr(p, "value")
c = c_attr is False and p_attr is False

obj2 = C(5)
p2 = weakref.proxy(obj2)
obj3 = C(5)
p3 = weakref.proxy(obj3)
d = p2 == p3

try:
    hash(p)
    e = False
except TypeError:
    e = True

r1 = weakref.proxy(obj)
r2 = weakref.proxy(obj)
f = r1 is r2

callback = lambda ref: None
q1 = weakref.proxy(obj, callback)
q2 = weakref.proxy(obj, callback)
g = q1 is not q2

h = repr(p).startswith("<weakproxy at 0x") and "; to 'C' at 0x" in repr(p)


def make_proxy():
    class T:
        def __init__(self):
            self.value = 7

        def __str__(self):
            return "T"

    t = T()
    return weakref.proxy(t)


dead = make_proxy()
gc.collect()
i = repr(dead).startswith("<weakproxy at 0x") and repr(dead).endswith("; dead>")

try:
    str(dead)
    j = False
except ReferenceError:
    j = True

try:
    dead.value
    k = False
except ReferenceError:
    k = True

try:
    dead.value = 1
    l = False
except ReferenceError:
    l = True

try:
    del dead.value
    m = False
except ReferenceError:
    m = True
