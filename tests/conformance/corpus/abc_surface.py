# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# ABCMeta 抽象标志、classmethod/局部类 super、property.__isabstractmethod__ 与多目标推导式异常清理。
import abc
import inspect

class Base:
    @classmethod
    def get(cls):
        return 'Base'

class Child(Base):
    @classmethod
    def get(cls):
        return super().get() + 'Child'

a = Child.get() == 'BaseChild' and Child().get() == 'BaseChild'

def local_super():
    class LBase:
        @classmethod
        def name(cls):
            return 'LBase'
    class LChild(LBase):
        @classmethod
        def name(cls):
            return super().name() + 'LChild'
    return LChild.name()

b = local_super() == 'LBaseLChild'

def method(self):
    return 1
method.flag = 'ok'
class Holder:
    m = method
c = Holder().m.flag == 'ok'

def getter(self):
    return 3
def setter(self, value):
    pass
setter.__isabstractmethod__ = True
d = property(getter, setter).__isabstractmethod__ is True

def abstract_getter(self):
    return 3
abstract_getter.__isabstractmethod__ = True
e = property(abstract_getter).__isabstractmethod__ is True

class AbstractProp(property):
    __isabstractmethod__ = True
f = AbstractProp(lambda self: 1).__isabstractmethod__ is True

class NotBool:
    def __bool__(self):
        raise ValueError('not bool')
    __len__ = __bool__
def bad_getter(self):
    pass
bad_getter.__isabstractmethod__ = NotBool()
try:
    property(bad_getter).__isabstractmethod__
    g = False
except ValueError:
    g = True

class Abstract(metaclass=abc.ABCMeta):
    @abc.abstractmethod
    def run(self):
        pass
h = inspect.isabstract(Abstract) and bool(Abstract.__flags__ & inspect.TPFLAGS_IS_ABSTRACT)

class Concrete(Abstract):
    def run(self):
        return 1
i = not inspect.isabstract(Concrete) and not (Concrete.__flags__ & inspect.TPFLAGS_IS_ABSTRACT)

def raise_error():
    raise ValueError('boom')
try:
    [key for key, value in [('k', 'v')] if raise_error()]
    j = False
except ValueError:
    j = True

class AbstractWithProperty(metaclass=abc.ABCMeta):
    @property
    @abc.abstractmethod
    def foo(self):
        return 3
    @foo.setter
    @abc.abstractmethod
    def foo(self, value):
        pass
try:
    class Failing(AbstractWithProperty):
        def bar(self):
            pass
        bar.__isabstractmethod__ = NotBool()
        foo = property(bar)
    k = False
except ValueError:
    k = True
