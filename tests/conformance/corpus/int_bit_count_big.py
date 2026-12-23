# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# int.bit_count 支持任意精度整数。
a = (1 << 5000).bit_count() == 1
b = (2**2000 - 1).bit_count() == 2000
c = (-1).bit_count() == 1
d = (0).bit_count() == 0
e = (2**100 + 2**50).bit_count() == 2

class Indexable:
    def __index__(self):
        return 2**100

f = bin(2**100) == '0b1' + '0' * 100
g = oct(2**100) == '0o1' + '0' * 33
h = hex(2**100) == '0x1' + '0' * 25
i = bin(Indexable()) == '0b1' + '0' * 100
