# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 负数底数浮点幂转复数、零底无穷指数，以及 array B/b 的字节存储。
import operator
from array import array

a = type(pow(-2.0, 0.5)) is complex
b = type(operator.pow(-2.0, 0.5)) is complex
c = type((-2.0) ** 0.5) is complex
d = type(pow(-2.0, -2000.5)) is complex
e = pow(-2.0, -2000.0) == 0.0
f = pow(-0.0, float('-inf')) == float('inf')
g = False
try:
    pow(0.0, -1.0)
except ZeroDivisionError:
    g = True
h = False
try:
    pow(-0.0, -1.0)
except ZeroDivisionError:
    h = True
i = type(pow(-2.0, 2.0)) is float and pow(-2.0, 2.0) == 4.0
j = type(pow(-2.0, -2.0)) is float and pow(-2.0, -2.0) == 0.25
arr = array('B', b' 3.14  ')
k = len(arr) == 7
l = arr.tobytes() == b' 3.14  '
m = arr.tolist() == [32, 51, 46, 49, 52, 32, 32]
n = repr(arr) == "array('B', [32, 51, 46, 49, 52, 32, 32])"
o = float(arr) == 3.14
neg = array('b', b'\xff\x01')
p = neg.tolist() == [-1, 1]
q = neg.tobytes() == b'\xff\x01'
empty = array('i')
r = len(empty) == 0 and empty.tobytes() == b'' and empty.tolist() == []
s = False
try:
    float(array('B', b'A' * 16))
except ValueError:
    s = True
