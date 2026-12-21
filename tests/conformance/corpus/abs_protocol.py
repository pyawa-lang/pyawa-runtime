# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# abs() 对所有对象走 __abs__ 协议（Fraction 等），不只是宿主对象。
from fractions import Fraction

class A:
    def __abs__(self):
        return 7

a = abs(Fraction(3, 2)) == Fraction(3, 2)
b = abs(Fraction(-3, 2)) == Fraction(3, 2)
c = abs(A()) == 7
d = abs(-5) == 5
e = abs(True) == 1
try:
    abs('x')
except TypeError:
    f = True
else:
    f = False
