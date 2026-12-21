# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 零参 super() 的 `self` 若被方法里的嵌套函数捕获，它在帧里是 **cell**；
# super() 必须取 cell 的内容，不能把 cell 对象当成 `__self__`。
class Base:
    def value(self):
        return "base"


class Child(Base):
    def value(self):
        get_self = lambda: self
        assert get_self() is self
        return super().value() + "-child"


x = Child().value()
