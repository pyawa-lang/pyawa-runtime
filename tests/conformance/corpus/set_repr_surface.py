# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 64：递归 set／frozenset／子类 repr 的循环占位文本。
class ReprWrapper:
    def __repr__(self):
        return repr(self.value)


class RS(set):
    pass


class RFS(frozenset):
    pass


wrapper = ReprWrapper()
current = {wrapper}
wrapper.value = current
a = repr(current) == "{set(...)}"
wrapper = ReprWrapper()
current = frozenset([wrapper])
wrapper.value = current
b = repr(current) == "frozenset({frozenset(...)})"
wrapper = ReprWrapper()
current = RS([wrapper])
wrapper.value = current
c = repr(current) == "RS({RS(...)})"
wrapper = ReprWrapper()
current = RFS([wrapper])
wrapper.value = current
d = repr(current) == "RFS({RFS(...)})"
