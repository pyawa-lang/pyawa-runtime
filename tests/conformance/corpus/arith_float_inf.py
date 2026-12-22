# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 浮点无穷必须按 IEEE 传播，不能被当成"整数溢出转 float"而报 OverflowError。
import math

inf = math.inf
a = inf + 1.0 == inf
b = inf * 2.0 == inf
c = 1.0 - inf == -inf
d = math.isnan(inf - inf)
e = math.isnan(inf * 0.0)
f = 1.0 / inf == 0.0
g = (-inf) < 0.0
h = sum([inf, 1.0]) == inf
try:
    10**400 + 1.0
except OverflowError:
    i = True
else:
    i = False
