# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# math 特殊值/参数协议：NaN、inf 定义域、溢出、参数个数、floor/ceil/trunc。
import math
from fractions import Fraction

class Floor:
    def __floor__(self):
        return 42

class Ceil:
    def __ceil__(self):
        return 43

class Trunc:
    def __trunc__(self):
        return 44

class NoFloor:
    pass

class FloorNone(float):
    __floor__ = None

class FloatLike:
    def __float__(self):
        return 41.9

class BadDescr:
    def __get__(self, obj, objtype=None):
        raise ValueError('bad')

class BadFloat:
    __float__ = BadDescr()

a = math.isnan(math.asin(float('nan'))) and math.isnan(math.acos(float('nan')))
b = False
try:
    math.sin(float('inf'))
except ValueError:
    b = True
c = False
try:
    math.cos(float('inf'))
except ValueError:
    c = True
d = False
try:
    math.tan(float('-inf'))
except ValueError:
    d = True
e = False
try:
    math.exp(1000000)
except OverflowError:
    e = True
f = False
try:
    math.pow(1e100, 1e100)
except OverflowError:
    f = True
g = False
try:
    math.pow(-1.0, 2.3)
except ValueError:
    g = True
h = False
try:
    math.fmod(float('inf'), 1.0)
except ValueError:
    h = True
i = False
try:
    math.atan2(1.0, 2.0, 3.0)
except TypeError:
    i = True
j = False
try:
    math.lcm(120, 0, 84.0)
except TypeError:
    j = True
k = False
try:
    math.prod([10, 20], 1)
except TypeError:
    k = True
l = 2302.0 < math.log(10**1000) < 2303.0
m = math.log2(2**2000) == 2000.0
n = math.log10(10**1000) > 999.9
o = math.floor(Floor()) == 42
p = math.ceil(Ceil()) == 43
q = math.trunc(Trunc()) == 44
r = math.floor(FloatLike()) == 41
s = False
try:
    math.floor(FloorNone())
except TypeError:
    s = True
t = False
try:
    math.trunc(NoFloor())
except TypeError:
    t = True
u = False
try:
    math.floor(1, 2)
except TypeError:
    u = True
try:
    math.log(-1.1)
except ValueError as error:
    v = str(error) == 'expected a positive input, got -1.1'

x = float(Fraction(1, 10**400)) == 0.0
y = 1 / 10**400 == 0.0
z = 10**400 / 10**400 == 1.0
aa = 10**400 / 10**399 == 10.0

ab = math.nextafter(-math.ldexp(1.0, -1074), 0.0) == 0.0
ac = math.copysign(1.0, math.nextafter(-math.ldexp(1.0, -1074), 0.0)) == -1.0
ad = math.atanh(-0.9999999999999999) == -18.714973875118524
ae = False
try:
    math.sinh(720.0)
except OverflowError:
    ae = True
af = False
try:
    math.cosh(720.0)
except OverflowError:
    af = True
ag = math.hypot(1.5, 1.5, 0.5) == math.hypot(1.5, 0.5, 1.5)
ah = math.dist((1.5, 1.5, 0.5), (0, 0, 0)) == math.dist((1.5, 0.5, 1.5), (0, 0, 0))

ai = False
try:
    math.expm1(1000.0)
except OverflowError:
    ai = True
aj = math.expm1(float('inf')) == float('inf')
ak = False
try:
    math.dist([1], [BadFloat()])
except ValueError:
    ak = True
