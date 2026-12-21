# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 实例属性遮蔽同名方法时，方法内联缓存必须失效（不能继续调类型字典里的旧方法）。
class A:
    def f(self, x):
        return x.lower()


a = A()


def call(obj, value):
    return obj.f(value)


print(call(a, "X"))
a.f = lambda value: value
print(call(a, 1))
