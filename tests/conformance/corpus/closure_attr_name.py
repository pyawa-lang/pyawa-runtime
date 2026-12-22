# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 方法属性名不能被误当成闭包自由变量：外层同名局部不能污染方法参数/局部。
def outer():
    value = 999
    class C:
        def __init__(self, value):
            self.value = value
        def get(self):
            return self.value
    obj = C(1729)
    return obj.value, obj.get(), C.__init__.__code__.co_freevars, C.get.__code__.co_freevars

result = outer()
a = result[0] == 1729
b = result[1] == 1729
c = result[2] == ()
d = result[3] == ()

def outer_free():
    value = 999
    class C:
        def get(self):
            return value
    return C().get()

e = outer_free() == 999

def make():
    x = 10
    def inner():
        return x
    return inner()

f = make() == 10
