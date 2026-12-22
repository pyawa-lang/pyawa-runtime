# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# math.hypot：多参数逐项 hypot、溢出/下溢、inf/nan、关键字拒绝、大整数转换。
import math

a = math.hypot(3, 4) == 5.0
b = math.hypot() == 0.0
c = math.copysign(1.0, math.hypot(-0.0)) == 1.0
d = math.hypot(float('inf'), float('nan')) == float('inf')
e = math.isnan(math.hypot(float('nan'), 1.0))
f = math.hypot(1e308, 1e308) > 1e308
g = math.hypot(1e-300, 1e-300) > 0.0
try:
    math.hypot(x=1)
except TypeError:
    h = True
else:
    h = False
try:
    math.hypot(1, 10**400)
except (ValueError, OverflowError):
    i = True
else:
    i = False
j = math.hypot(float.fromhex('0x1.10e89518dca48p+29'),
               float.fromhex('0x1.1970f7565b7efp+30')) == 1311878501.7832494
