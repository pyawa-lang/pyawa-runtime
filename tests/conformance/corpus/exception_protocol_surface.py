# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 异常构造协议、OSError errno 映射、BlockingIOError.characters_written、type.__base__ 与 with 协议错误。
import errno

a = type(OSError(errno.EEXIST, 'x')).__name__
b = type(OSError(errno.ENOENT, 'x')).__name__

class InitSub(OSError):
    def __init__(self, message, extra):
        self.extra = extra
        super().__init__(message)

init_sub = InitSub('message', 'extra')
c = init_sub.args == ('message',)
d = init_sub.extra

class NewSub(OSError):
    def __new__(cls, message, extra):
        self = super().__new__(cls, message)
        self.extra = extra
        return self

new_sub = NewSub('message', 'extra')
e = new_sub.args == ('message',)
f = new_sub.extra

g = BlockingIOError('a', 'b', 3).characters_written
h = hasattr(BlockingIOError('a', 'b', 'c'), 'characters_written')
i = hasattr(BlockingIOError('a', 'b'), 'characters_written')

class Base:
    pass

class Derived(Base):
    pass

j = Derived.__base__ is Base

class Left:
    pass

class Combo(Left, dict):
    pass

k = Combo.__base__ is dict

def missing_enter_message():
    class C:
        def __exit__(self, *exc):
            pass
    try:
        with C():
            pass
    except TypeError as error:
        return str(error)
    return ''

l = missing_enter_message()

def missing_exit_message():
    class D:
        def __enter__(self):
            pass
    try:
        with D():
            pass
    except TypeError as error:
        return str(error)
    return ''

m = missing_exit_message()

class CustomInit(Exception):
    def __init__(self, message, extra):
        super().__init__(message)

class CustomNew(Exception):
    def __new__(cls, message, extra):
        return super().__new__(cls, message)

n = CustomInit('message', 'extra').args == ('message',)
o = CustomNew('message', 'extra').args == ('message', 'extra')

def async_manager_with_sync_with():
    class AsyncOnly:
        async def __aenter__(self):
            return self
        async def __aexit__(self, *exc):
            return False
    try:
        with AsyncOnly():
            pass
    except TypeError as error:
        return str(error)
    return ''

p = async_manager_with_sync_with()
