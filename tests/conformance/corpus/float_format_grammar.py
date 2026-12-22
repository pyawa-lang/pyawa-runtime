# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 浮点格式化：NaN/Inf、无类型精度、分组、#、类型级 str.strip 与 object.__hash__。
INF = float('inf')
NAN = float('nan')
x = 123456.123456

a = format(INF, 'f') == 'inf'
b = format(NAN, 'F') == 'NAN'
c = format(INF, '+f') == '+inf'
d = format(NAN, '+F') == '+NAN'
e = format(-NAN, ' f') == ' nan'
f = format(123.456, '.4') == '123.5'
g = format(1234.56, '.4') == '1.235e+03'
h = format(12345.6, '.4') == '1.235e+04'
i = format(x, '._f') == '123456.123_456'
j = format(x, '_._f') == '123_456.123_456'
k = format(x, '023_.10_f') == '0_123_456.123_456_000_0'
l = format(x, '022_.10_f') == '0_123_456.123_456_000_0'
m = format(x, '>021_._f') == '000000123_456.123_456'
n = format(x, '<021_._f') == '123_456.123_456000000'
o = format(x, '+.11_e') == '+1.234_561_234_56e+05'
p = format(x, '+.11,e') == '+1.234,561,234,56e+05'
q = format(x, '023_.10_e') == '0_001.234_561_234_6e+05'
r = format(234.56, '#.6g') == '234.560'
s = format(0.0, '#.0f') == '0.'
t = format(20.0, '#.2g') == '20.'
u = format(2.0, '#.2g') == '2.0'
v = format(2.0, '#.0g') == '2.'
w = False
try:
    format(x, '._6f')
except ValueError:
    w = True
y = False
try:
    format(x, '.6_n')
except ValueError:
    y = True
z = False
try:
    format(x, 's')
except ValueError:
    z = True
aa = str.strip('  a  ') == 'a'
ab = list(map(str.strip, [' a ', ' b '])) == ['a', 'b']
nan = float('nan')
ac = hash(nan) == object.__hash__(nan)

class H:
    def __hash__(self):
        return 42

class F(float, H):
    pass

value = F('nan')
ad = hash(value) == object.__hash__(value) and hash(value) != 42
