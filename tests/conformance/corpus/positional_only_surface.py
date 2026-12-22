# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 仅位置形参的语法校验、关键字绑定错误报文、仅关键字默认值次序、code._varname_from_oparg。
def positional_defaults(a, b=1, /, c=2, *, d=1, e):
    return a + b + c + d + e

a = positional_defaults(1, e=5) == 10

def keyword_only_default_order(a=1, *, b=1, c):
    return a + b + c

b = keyword_only_default_order(c=3) == 5

def bad_lambda_params():
    try:
        compile('lambda a, b=5, /, c: None', '<test>', 'exec')
    except SyntaxError as error:
        return error.msg
    return ''

c = bad_lambda_params()

def bad_positional_default_order():
    try:
        compile('def f(a=1, b, /): pass', '<test>', 'exec')
    except SyntaxError as error:
        return error.msg
    return ''

d = bad_positional_default_order()

def positional_only_keyword_error():
    def f(a, b, /, c=1):
        pass
    try:
        f(a=1, b=2)
    except TypeError as error:
        return str(error)
    return ''

e = positional_only_keyword_error()

def outer(x):
    def inner(y):
        return x + y
    return inner

inner = outer(1)
f = (inner.__code__._varname_from_oparg(0) == 'y'
     and inner.__code__._varname_from_oparg(1) == 'x')
