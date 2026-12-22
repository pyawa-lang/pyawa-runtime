# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# property 的构造、__doc__ 拷贝、__name__/__set_name__ 与描述符错误文案。
def getter(self):
    """getter doc"""
    return 1

def other_getter(self):
    """other doc"""
    return 2

def setter(self, value):
    pass

prop_explicit = property(fget=getter, doc="explicit")
a = prop_explicit.fget is getter and prop_explicit.fset is None and prop_explicit.fdel is None and prop_explicit.__doc__ == "explicit"

b = property(getter).__doc__ == "getter doc"

p3 = property(other_getter)
p4 = p3.getter(getter)
c = p3.__doc__ == "other doc" and p4.__doc__ == "getter doc"

p5 = property(getter)
p5.__doc__ = "user"
p6 = p5.getter(other_getter)
d = p5.__doc__ == "user" and p6.__doc__ == "other doc"

def undocumented(self):
    return 3

p7 = property(undocumented)
p7.__doc__ = "user2"
p8 = p7.getter(getter)
e = p7.__doc__ == "user2" and p8.__doc__ == "user2"

class Named:
    first = property(getter)
    second = property(other_getter)
f = Named.first.__name__ == "first" and Named.second.__name__ == "second"

after = property(getter)
g = after.__name__ == "getter"
after.__name__ = None
h = after.__name__ is None

try:
    property(None, setter).__name__
    i = False
except AttributeError as exc:
    i = str(exc) == "'property' object has no attribute '__name__'"

class Err:
    def __getattr__(self, attr):
        raise RuntimeError("fail")

try:
    property(Err()).__name__
    j = False
except RuntimeError as exc:
    j = str(exc) == "fail"

class Holder:
    unread = property()

try:
    Holder().unread
    k = False
except AttributeError as exc:
    k = str(exc) == "property 'unread' of 'Holder' object has no getter"

class NoName:
    pass

NoName.blank = property()
try:
    NoName().blank
    l = False
except AttributeError as exc:
    l = str(exc) == "property of 'NoName' object has no getter"

class SetterMissing:
    thing = property(getter)

try:
    SetterMissing().thing = 1
    m = False
except AttributeError as exc:
    m = str(exc) == "property 'thing' of 'SetterMissing' object has no setter"

try:
    property().__set_name__()
    n = False
except TypeError as exc:
    n = str(exc) == "__set_name__() takes 2 positional arguments but 0 were given"

class Slotted(property):
    __slots__ = ()

try:
    class WithDoc:
        @Slotted
        def spam(self):
            """spam doc"""
            return 1
    o = False
except AttributeError:
    o = True

class SlottedDoc(property):
    __slots__ = ("__doc__",)

sd = SlottedDoc(doc="slot doc")
qq = property()
qq.__init__(getter)
p = sd.__doc__ == "slot doc" and qq.fget is getter and qq.__doc__ == "getter doc"
