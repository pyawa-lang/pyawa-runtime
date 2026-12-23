# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# float.hex 形状：正规／次正规／±0／inf／nan；类级 float.hex 也可用。
a = (0.0).hex() == '0x0.0p+0'
b = (-0.0).hex() == '-0x0.0p+0'
c = (1.5).hex() == '0x1.8000000000000p+0'
d = (5e-324).hex() == '0x0.0000000000001p-1022'
e = float('inf').hex() == 'inf'
f = float('nan').hex() == 'nan'
g = float.hex(1.5) == (1.5).hex()
h = float.fromhex((1.5).hex()) == 1.5
