# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# math 余下公开名与 __float__/__index__ 参数转换。
import math
from decimal import Decimal

class FloatLike:
    def __float__(self):
        return 2.5

class Indexable:
    def __index__(self):
        return 3

a = math.acosh(2.0) > 1.3
b = math.asinh(1.0) > 0.8
c = math.atanh(0.5) > 0.5
d = math.fma(2.0, 3.0, 4.0) == 10.0
e = math.remainder(3.5, 1.0) == -0.5
f = math.dist((1, 2), (4, 6)) == 5.0
g = math.comb(5, 2) == 10
h = math.perm(5, 2) == 20
i = math.comb(2**100, 2) == 2**100 * (2**100 - 1) // 2
j = math.sqrt(Decimal(4)) == 2.0
k = math.sqrt(FloatLike()) == math.sqrt(2.5)
l = math.gcd(Indexable(), Indexable()) == 3
m = math.erf(0.0) == 0.0
n = math.gamma(2.0) == 1.0
o = math.erf(float('inf')) == 1.0
p = math.erf(-float('inf')) == -1.0
q = math.perm(2**100, 2) == 2**100 * (2**100 - 1)
