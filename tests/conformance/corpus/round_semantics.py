# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round()：None/大 ndigits、舍入模式、溢出与特殊值。
import math

a = round(2.5) == 2 and type(round(2.5)) is int
b = round(3.5) == 4 and round(-1.5) == -2
c = round(1.23, None) == 1 and type(round(1.23, None)) is int
d = round(1.23, ndigits=None) == 1
e = round(2.675, 2) == 2.67
f = round(1234.5678, -2) == 1200.0
g = round(1e-320, 324) == 1e-320
h = round(1.4e-315, 315) == 1e-315
i = round(1e300, 2**100) == 1e300
j = round(-123.456, -400) == 0.0
k = math.copysign(1.0, round(-123.456, -400)) == -1.0
l = math.copysign(1.0, round(123.456, -400)) == 1.0
m = False
try:
    round(1.6e308, -308)
except OverflowError:
    m = True
n = round(float('inf'), 0) == float('inf')
o = math.isnan(round(float('nan'), 0))
p = False
try:
    round(float('inf'))
except OverflowError:
    p = True
q = False
try:
    round(float('nan'))
except ValueError:
    q = True
r = False
try:
    round(float('inf'), 0.0)
except TypeError:
    r = True
s = False
try:
    round(-0.0, 1j)
except TypeError:
    s = True
t = type(round(1e300)) is int
u = round(7, 2) == 7 and type(round(7, 2)) is int
v = round(35.0, -1) == 40.0 and round(45.0, -1) == 40.0
