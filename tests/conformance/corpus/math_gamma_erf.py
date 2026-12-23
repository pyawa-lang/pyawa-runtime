# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# math 的高精度核：gamma/lgamma/erf/erfc 与两参 hypot 的精确舍入。
import math

a = math.gamma(2.5) == math.gamma(2.5)
b = math.isclose(math.gamma(2.5), 1.329340388179137, rel_tol=1e-15)
c = math.isclose(math.gamma(-100.5), -3.3536908198076787e-159, rel_tol=1e-13)
d = math.gamma(1.0) == 1.0
e = math.gamma(1e-160) == 1e160
f = math.gamma(float('inf')) == float('inf')
g = math.isnan(math.gamma(float('nan')))
h = False
try:
    math.gamma(0.0)
except ValueError:
    h = True
i = False
try:
    math.gamma(-1.0)
except ValueError:
    i = True
j = False
try:
    math.gamma(float('-inf'))
except ValueError:
    j = True
k = False
try:
    math.gamma(5.5e-309)
except OverflowError:
    k = True
l = math.isfinite(math.gamma(5.6e-309))
m = math.lgamma(1.0) == 0.0 and math.lgamma(2.0) == 0.0
n = math.isclose(math.lgamma(0.5), 0.5723649429247004, rel_tol=1e-14)
o = math.isclose(math.lgamma(2.5), 0.28468287047291918, rel_tol=1e-13)
p = math.isclose(math.lgamma(5e-324), 744.44007192138122, rel_tol=1e-14)
q = math.lgamma(float('-inf')) == float('inf')
r = math.isnan(math.lgamma(float('nan')))
s = False
try:
    math.lgamma(0.0)
except ValueError:
    s = True
t = False
try:
    math.lgamma(1.7e308)
except OverflowError:
    t = True
u = math.lgamma(2.55998332785163e305) == 1.79769313486231e308
v = math.erf(0.0) == 0.0
w = math.isclose(math.erf(1.0), 0.84270079294971489, rel_tol=1e-14)
x = math.isclose(math.erf(2.0), 0.99532226501895271, rel_tol=1e-14)
y = math.erf(1e150) == 1.0 and math.erf(-1e150) == -1.0
z = math.erfc(0.0) == 1.0
aa = math.isclose(math.erfc(1.0), 0.15729920705028513, rel_tol=1e-14)
ab = math.isclose(math.erfc(26.2), 1.6432507924389461e-300, rel_tol=1e-12)
ac = math.erfc(27.2) == 1e-323
ad = math.erfc(27.4) == 0.0
ae = math.erfc(1e150) == 0.0 and math.erfc(-1e150) == 2.0
af = math.erf(float('inf')) == 1.0 and math.erf(float('-inf')) == -1.0
ag = math.erfc(float('inf')) == 0.0 and math.erfc(float('-inf')) == 2.0
ah = math.hypot(
    float.fromhex('0x1.e930b9cd99035p+29'),
    float.fromhex('0x1.5a1030e18dff9p+30'),
) == float.fromhex('0x1.a7c6cc1ed3fcdp+30')
ai = math.hypot(1.5, 1.5, 0.5) == math.hypot(1.5, 0.5, 1.5)
aj = math.hypot(float('nan'), float('inf')) == float('inf')
ak = math.hypot(float('nan'), 1.0)
al = math.isnan(ak)
