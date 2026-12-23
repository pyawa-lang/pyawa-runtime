# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 63：set.__init__、构造器关键字拒绝、自定义 __init__/__new__ 子类与生成器构造。
class S(set):
    pass


class F(frozenset):
    pass


class T(set):
    def __init__(self, x=0):
        self.x = x


class SInit(set):
    def __init__(self, arg, newarg=None):
        super().__init__(arg)
        self.newarg = newarg


class SNew(set):
    def __new__(cls, arg, newarg=None):
        self = super().__new__(cls, arg)
        self.newarg = newarg
        return self


class FInit(frozenset):
    def __init__(self, arg, newarg=None):
        self.newarg = newarg


class FNew(frozenset):
    def __new__(cls, arg, newarg=None):
        self = super().__new__(cls, arg)
        self.newarg = newarg
        return self


def caught(call):
    try:
        call()
    except Exception as exc:
        return type(exc).__name__ + "|" + str(exc)
    return "ok"


current = set("abc")
current.__init__("de")
a = current == {"d", "e"} and type(current) is set
current = {1, 2}
current.__init__()
b = current == set()
current = {1}
result = caught(lambda: current.__init__(a=1))
c = result == "TypeError|set() takes no keyword arguments" and current == {1}
current = {1}
result = caught(lambda: current.__init__([2], 3))
d = result == "TypeError|set expected at most 1 argument, got 2" and current == {1}
current = {1}
result = caught(lambda: current.__init__(1))
e = result == "TypeError|'int' object is not iterable" and current == set()
current = {1, 2}
current.__init__(current)
f = current == set()
current = S("abc")
current.__init__("de")
g = current == {"d", "e"} and type(current) is S
current = S()
result = caught(lambda: current.__init__([1], 2))
h = result == "TypeError|S expected at most 1 argument, got 2"
current = T()
current.__init__(x=5)
i = current.x == 5 and type(current) is T
j = (
    caught(lambda: set(sequence=())) == "TypeError|set() takes no keyword arguments"
    and caught(lambda: frozenset(sequence=()))
    == "TypeError|frozenset() takes no keyword arguments"
    and caught(lambda: S(sequence=())) == "TypeError|set() takes no keyword arguments"
    and caught(lambda: F(sequence=()))
    == "TypeError|frozenset() takes no keyword arguments"
)
s_init = SInit([1, 2], newarg=3)
s_new = SNew([1, 2])
f_init = FInit([1, 2], newarg=3)
f_new = FNew([1, 2], newarg=3)
k = (
    type(s_init) is SInit
    and set(s_init) == {1, 2}
    and s_init.newarg == 3
    and type(s_new) is SNew
    and set(s_new) == {1, 2}
    and s_new.newarg is None
    and type(f_init) is FInit
    and set(f_init) == {1, 2}
    and f_init.newarg == 3
    and type(f_new) is FNew
    and set(f_new) == {1, 2}
    and f_new.newarg == 3
)
l = caught(lambda: SNew([1, 2], newarg=3)) == "TypeError|set() takes no keyword arguments"
generator_set = set(x for x in "ab")
current = {1}
current.__init__(x for x in "cd")
m = generator_set == {"a", "b"} and current == {"c", "d"}
