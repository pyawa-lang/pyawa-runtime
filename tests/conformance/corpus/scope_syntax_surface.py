# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# form feed 空白、模块/类作用域的 yield、函数/类作用域的 import *；
# 以及 lambda 内的 yield 仍合法。
def error_message(source):
    try:
        compile(source, '<test>', 'exec')
    except SyntaxError as error:
        return error.msg
    return ''

a = error_message('if True:\n    yield\n')
b = error_message('def f():\n    from x import *\n')
c = compile(' \n\t\f', '<test>', 'exec') is not None
d = compile('def f():\n    yield 1\n', '<test>', 'exec') is not None
e = compile('x = lambda: (yield)\n', '<test>', 'exec') is not None
f = error_message('class C:\n    yield\n')
g = compile('if True:\n    from x import *\n', '<test>', 'exec') is not None
