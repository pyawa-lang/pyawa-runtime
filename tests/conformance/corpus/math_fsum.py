# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# math.fsum：精确二进制累加、最近偶数舍入，以及 inf/NaN/溢出。
import math

class FloatLike:
    def __float__(self):
        return 1.0

a = math.fsum([]) == 0.0
b = math.fsum([1e100, 1.0, -1e100, 1e-100, 1e50, -1.0, -1e50]) == 1e-100
c = math.fsum([2.0**53, -0.5, -2.0**-54]) == 2.0**53 - 1.0
d = math.fsum([2.0**53, 1.0, 2.0**-100]) == 2.0**53 + 2.0
e = math.fsum([1e16, 1.0, 1e-16]) == 10000000000000002.0
f = math.fsum([1.0, -1.0]) == 0.0
g = math.copysign(1.0, math.fsum([-0.0])) == 1.0
h = math.fsum([1.0, math.inf]) == math.inf
i = math.isnan(math.fsum([1.0, math.nan]))
j = math.fsum([1.0, FloatLike()]) == 2.0
k = False
try:
    math.fsum([math.inf, -math.inf])
except ValueError:
    k = True
l = False
try:
    math.fsum([1e308, 1e308])
except OverflowError:
    l = True
m = False
try:
    math.fsum([10**1000])
except OverflowError:
    m = True
n = math.fsum([1.0 / n for n in range(1, 1001)]) == float.fromhex('0x1.df11f45f4e61ap+2')
