# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round/pow/divmod 协议、format 的 spec 类型、complex 子类布局、
# 类型 __qualname__ 旁表与 typing/enum 的类元数据可见性。
import enum
import typing
from fractions import Fraction

def capture_error(function):
    try:
        function()
    except TypeError as error:
        return str(error)
    return ''

class Rounder:
    def __init__(self):
        self.seen = None
    def __round__(self, *args):
        self.seen = len(args)
        return 1 if not args else 2

r1 = Rounder(); v1 = round(r1); s1 = r1.seen
r2 = Rounder(); v2 = round(r2, None); s2 = r2.seen
r3 = Rounder(); v3 = round(r3, 2); s3 = r3.seen
a = (v1 == 1 and s1 == 0 and v2 == 1 and s2 == 0 and v3 == 2 and s3 == 1)

class Power:
    def __pow__(self, *args):
        return ('pow', args)
    def __rpow__(self, *args):
        return ('rpow', args)

p = Power()
b = (pow(p, 2) == ('pow', (2,)) and pow(p, 2, 3) == ('pow', (2, 3))
     and pow(2, p) == ('rpow', (2,)) and pow(2, p, 3) == ('rpow', (2, 3)))

class NotPower:
    def __pow__(self, *args):
        return NotImplemented
    def __rpow__(self, *args):
        return NotImplemented

c = (capture_error(lambda: pow(NotPower(), 2, 3)) == "unsupported operand type(s) for ** or pow(): 'NotPower', 'int', 'int'"
     and capture_error(lambda: pow('a', 2)) == "unsupported operand type(s) for ** or pow(): 'str' and 'int'")

d = (round(Fraction(-1, 10)) == 0 and round(Fraction(-15, 10)) == -2
     and round(Fraction(-15, 100), 1) == Fraction(-2, 10))
e = (pow(Fraction(2, 3), 2) == Fraction(4, 9)
     and pow(Fraction(4), Fraction(1, 2)) == 2.0)
inf = float('inf')
f = (Fraction(1, 10) % inf == 0.1 and type(Fraction(1, 10) % inf) is float
     and divmod(Fraction(1, 10), inf) == (0.0, 0.1))
g = (capture_error(lambda: format(1.5, None)) == 'format() argument 2 must be str, not None'
     and capture_error(lambda: format(1, 3)) == 'format() argument 2 must be str, not int')

class MixedBase:
    def __init__(self, x, y):
        self.x = x
        self.y = y
class MixedComplex(MixedBase, complex):
    pass

m = MixedComplex(4, 3)
h = type(m) is MixedComplex and m.real == 4.0 and m.imag == 3.0 and m.x == 4 and m.y == 3

def make_class():
    class Nested:
        pass
    return Nested

N = make_class()
i = (N.__qualname__ == 'make_class.<locals>.Nested' and N.__name__ == 'Nested'
     and '__qualname__' not in N.__dict__ and '_abc_pyawa_qualname__' not in N.__dict__
     and '__pyawa_qualname__' not in N.__dict__)

class Renamed:
    pass

Renamed.__qualname__ = 'Changed'
Renamed.__name__ = 'Other'
j = (Renamed.__qualname__ == 'Changed' and Renamed.__name__ == 'Other'
     and '__qualname__' not in Renamed.__dict__)
k = issubclass(int, typing.SupportsInt) and issubclass(int, typing.SupportsIndex)

class Colour(enum.Enum):
    RED = 1
    GREEN = 2
    BLUE = 3

l = ([member.name for member in Colour] == ['RED', 'GREEN', 'BLUE']
     and Colour.RED.value == 1
     and '_abc_pyawa_qualname__' not in Colour.__dict__)
