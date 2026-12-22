# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# int.bit_count 支持任意精度整数。
a = (1 << 5000).bit_count() == 1
b = (2**2000 - 1).bit_count() == 2000
c = (-1).bit_count() == 1
d = (0).bit_count() == 0
e = (2**100 + 2**50).bit_count() == 2
