# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# math.factorial：任意精度结果、__index__、负数/过大/非整数错误。
import math

class Indexable:
    def __index__(self):
        return 5

a = math.factorial(0) == 1
b = math.factorial(20) == 2432902008176640000
c = math.factorial(100) == math.comb(100, 50) * math.factorial(50) * math.factorial(50)
d = math.factorial(Indexable()) == 120
try:
    math.factorial(-1)
except ValueError:
    e = True
else:
    e = False
try:
    math.factorial(10**100)
except OverflowError:
    f = True
else:
    f = False
try:
    math.factorial(5.0)
except TypeError:
    g = True
else:
    g = False
