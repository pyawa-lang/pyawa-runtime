# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# sum()/math.sumprod 走通用加减乘协议：类型保留、任意精度、Fraction/Decimal。
import math
from decimal import Decimal
from fractions import Fraction

a = sum([Fraction(1, 2), Fraction(1, 3)]) == Fraction(5, 6)
b = type(sum([Fraction(1, 2)])) is Fraction
c = sum([Decimal('0.5'), Decimal('0.25')]) == Decimal('0.75')
d = sum([2**100, 2**100]) == 2**101
e = math.sumprod([10, 20, 30], [1, 2, 3]) == 140
f = type(math.sumprod([Fraction(3, 5)], [Fraction(4, 5)])) is Fraction
g = math.sumprod([2**100], [2**100]) == 2**200
h = type(math.sumprod([], [])) is int
i = math.sumprod([Decimal('3.5')], [Decimal('4.5')]) == Decimal('15.75')
try:
    math.sumprod([10**1000], [1.0])
except OverflowError:
    j = True
else:
    j = False
