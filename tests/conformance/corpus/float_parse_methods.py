# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# float 构造语法、类型方法、fromhex 边界、repr 指数与模零符号。
import math

class Indexable:
    def __index__(self):
        return 7

a = float('0_0_0') == 0.0
b = float('  \u0663.\u0661\u0664  ') == 3.14
c = float('1_00_00.5') == 10000.5
d = float(Indexable()) == 7.0
e = False
try:
    float('++3.14')
except ValueError:
    e = True
f = False
try:
    float('._5')
except ValueError:
    f = True
g = False
try:
    float('1_.4')
except ValueError:
    g = True
h = False
try:
    float('1._4')
except ValueError:
    h = True
i = False
try:
    float('1e_1')
except ValueError:
    i = True
j = False
try:
    float('Na_N')
except ValueError:
    j = True
k = False
try:
    float('  123 456  ')
except ValueError as error:
    k = str(error) == "could not convert string to float: '  123 456  '"
l = False
try:
    float('\ud8f0')
except ValueError:
    l = True
m = False
try:
    float(x='3.14')
except TypeError:
    m = True
n = float(0.5).__floor__() == 0
o = float(-0.5).__ceil__() == 0
p = float(-1.5).__trunc__() == -1
q = float(1.5).__truediv__(3) == 0.5
r = float('1.23e167').__floor__() == 1.23e167
s = False
try:
    float('nan').__floor__()
except ValueError:
    s = True
t = False
try:
    float('inf').__ceil__()
except OverflowError:
    t = True
u = float.fromhex('0x0p123456789123456789') == 0.0
v = False
try:
    float.fromhex('0x1p1024')
except OverflowError:
    v = True
w = repr(9.999999999999e-5) == '9.999999999999e-05'
x = math.copysign(1.0, (-1.0) % (-1.0)) == -1.0
y = math.copysign(1.0, 1.0 % (-1.0)) == -1.0
z = math.copysign(1.0, (-1.0) % 1.0) == 1.0
