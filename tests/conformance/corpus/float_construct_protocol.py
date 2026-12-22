# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# float 构造协议：子类、__float__、from_number/fromhex 类方法、精确 hex、NaN 与 memoryview。
class FloatSubclass(float):
    pass

class OtherFloatSubclass(float):
    pass

class FloatLike:
    def __init__(self, value):
        self.value = value

    def __float__(self):
        return self.value

class MyIndex:
    def __init__(self, value):
        self.value = value

    def __index__(self):
        return self.value

class MyInt:
    def __init__(self, value):
        self.value = value

    def __int__(self):
        return self.value

class FooStr(str):
    def __float__(self):
        return float(str(self)) + 1

class FNew(float):
    def __new__(cls, value):
        return float.__new__(cls, value + 1)

class FInit(float):
    def __init__(self, value):
        self.foo = 'bar'

NAN = float('nan')

a = float(FloatSubclass(2.5)) == 2.5 and type(float(FloatSubclass(2.5))) is float
b = FloatSubclass(2.5) == 2.5
c = float(FooStr('8')) == 9.0
d = float.__float__(FloatSubclass(2.5)) == 2.5
e = float.from_number(314) == 314.0 and type(float.from_number(314)) is float
f = FloatSubclass.from_number(OtherFloatSubclass(3.14)) == 3.14 and type(FloatSubclass.from_number(OtherFloatSubclass(3.14))) is FloatSubclass
g = FloatSubclass.from_number(FloatLike(3.14)) == 3.14
h = float.from_number(NAN) is NAN
i = False
try:
    float.from_number('3.14')
except TypeError:
    i = True
j = False
try:
    float.from_number(MyInt(314))
except TypeError:
    j = True
k = False
try:
    float.from_number(b'3.14')
except TypeError:
    k = True
l = False
try:
    float.from_number(3.14j)
except TypeError:
    l = True
m = type(FloatSubclass.from_number(NAN)) is FloatSubclass
n = FNew.fromhex((1.5).hex()) == 2.5 and type(FNew.fromhex((1.5).hex())) is FNew
finit = FInit.fromhex((1.5).hex())
o = type(finit) is FInit and getattr(finit, 'foo', 'none') == 'bar'
p = float.fromhex('0x1.00000000000000001p-1075') == float.fromhex('0x1p-1074')
q = float.fromhex('-0x1.1p-1075') == -float.fromhex('0x1p-1074')
r = float.fromhex('0x0p-123456789123456789') == 0.0
s = False
try:
    float.fromhex('0x1p1024')
except OverflowError:
    s = True
t = float(memoryview(b'12.3')[1:4]) == 2.3
u = float(memoryview(b' 3.14 ')) == 3.14
v = (NAN == NAN) is False
w = (NAN != NAN) is True
x = NAN in [NAN]
y = NAN in {NAN: None}
z = [NAN] == [NAN]
aa = FloatSubclass.from_number(3.14) == 3.14 and type(FloatSubclass.from_number(3.14)) is FloatSubclass
ab = float.from_number(FloatLike(3.14)) == 3.14
