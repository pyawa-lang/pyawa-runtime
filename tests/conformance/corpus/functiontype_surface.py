# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 70：types.FunctionType 构造（name／defaults／kwdefaults／closure）。
import types


def make(a):
    def f(x, y=2, *, z=3):
        return a + x + y + z

    return f


f = make(10)
g = types.FunctionType(
    f.__code__,
    f.__globals__,
    "g",
    f.__defaults__,
    f.__closure__,
    f.__kwdefaults__,
)
a = (
    g.__name__ == "g"
    and g.__qualname__ == f.__qualname__
    and g(1) == 16
    and g(1, z=4) == 17
    and g.__defaults__ == (2,)
    and g.__kwdefaults__ == {"z": 3}
    and g.__closure__ is not None
)


def h(x):
    return x * 2


g2 = types.FunctionType(h.__code__, h.__globals__, "h2")
b = g2(3) == 6 and g2.__name__ == "h2" and g2.__defaults__ is None


def outer(a):
    def inner(b):
        return a + b

    return inner


inner = outer(5)
g3 = types.FunctionType(inner.__code__, inner.__globals__, "inner2", None, inner.__closure__)
c = g3(7) == 12 and g3.__closure__ is not None
