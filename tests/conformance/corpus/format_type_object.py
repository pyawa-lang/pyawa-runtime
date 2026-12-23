# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 类对象是 `type` 的实例；`format()` 的 `__format__` 必须按元类 MRO 找，
# 不能命中类体里写给实例的那条（TS-44 的特殊方法查找口径）。
class Meta(type):
    def __format__(self, spec):
        return "META" + spec


class C(metaclass=Meta):
    pass


class D:
    def __format__(self, spec):
        return "INSTANCE" + spec


x = format(type(42))
y = format(type("s"))
z = f"prefix {type([])}"
w = format(C, "!")
v = format(D(), "!")
