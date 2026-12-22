# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# float.fromhex 次正规数缩放与符号零；2^-1074 不能被 powi 下溢成 0。
import sys

a = float.fromhex('1p-1074') == 5e-324
b = float.fromhex('1p-1074').hex() == '0x0.0000000000001p-1022'
c = float.fromhex('0x1p-1022') == sys.float_info.min
d = float.fromhex('0x1.8p+1') == 3.0
e = float.fromhex('-0x0p0') == 0.0
f = float.fromhex('-0x0p0').hex() == '-0x0.0p+0'
