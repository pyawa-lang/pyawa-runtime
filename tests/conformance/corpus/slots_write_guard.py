# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# __slots__ 在 STORE_ATTR 快路径上也要生效；无 __slots__ 的子类仍可有实例字典。
class Slotted:
    __slots__ = ['x']

s = Slotted()
s.x = 1
try:
    s.y = 2
    a = False
except AttributeError:
    a = True
b = s.x == 1

class Subclass(Slotted):
    pass

sub = Subclass()
sub.y = 3
c = sub.y == 3

class DictSlotted(dict):
    __slots__ = ['default']
    def __init__(self, default=None):
        self.default = default

d = DictSlotted(1)
try:
    d.x1 = 1
    e = False
except AttributeError:
    e = True
f = d.default == 1
