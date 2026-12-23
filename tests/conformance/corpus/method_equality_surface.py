# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 69：bound method 的相等性（function + self）、不同 self／函数、非 method 与深拷贝绑定。
import copy


class Foo:
    def m(self):
        pass

    def n(self):
        pass


f = Foo()
g = Foo()
f.b = f.m
a = f.m == f.m and f.m == f.b and not (f.m != f.b)
b = f.m != g.m and f.m != f.n and not (f.m == g.m) and not (f.m == f.n)
c = not (f.m == f) and f.m != f and not (f.m == 1)
h = copy.deepcopy(f)
d = h.m == h.b and h.b.__self__ is h and h.m.__self__ is h and h.b() is None
