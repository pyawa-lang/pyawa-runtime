# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# math 的二进制指数运算：ldexp/frexp/exp2/ulp。
import math
import sys

a = math.ldexp(1.0, 10) == 1024.0
b = math.frexp(8.0) == (0.5, 4)
c = math.exp2(10) == 1024.0
d = math.ulp(1.0) == sys.float_info.epsilon
e = math.ldexp(1.0, -1074) == 5e-324
try:
    math.ldexp(1.0, 1000000)
except OverflowError:
    f = True
else:
    f = False
try:
    math.frexp()
except TypeError:
    g = True
else:
    g = False
