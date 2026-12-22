# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 作用域运行时语义（round 44）：cell 解引用后的 locals()、内联推导式 cell 目标、
# 本地 cell／自由变量的未绑定错误类型、eval 隐式命名空间与含 freevar 的 code 对象、
# 嵌套 global 在 exec 分离命名空间中的模块级写入、类体名字与闭包的交互。
# 1. locals() 看到解引用后的 cell 与 freevar
def locals_cells_f(x):
    def g(y):
        def h(z):
            return y + z
        w = x + y
        y += 3
        return locals()
    return g

local_dict = locals_cells_f(2)(4)
a = local_dict["x"] == 2 and local_dict["y"] == 7 and local_dict["w"] == 6

# 2. 内联推导式的目标占 cell 槽时，locals() 看到的是临时值
def comprehension_cell_f():
    lambda: k
    k = 1
    return [locals() for k in [0]]

comprehension_locals = comprehension_cell_f()
b = comprehension_locals[0]["k"] == 0

# 3. 本地 cell 未绑定 -> UnboundLocalError；自由变量未绑定 -> NameError
def local_unbound_f():
    def inner():
        return y
    value = y
    y = 1
    return value

try:
    local_unbound_f()
except UnboundLocalError:
    local_unbound = "local"
except BaseException:
    local_unbound = "other"
else:
    local_unbound = "none"


def free_unbound_f():
    def inner():
        return y
    inner()
    y = 1


try:
    free_unbound_f()
except UnboundLocalError:
    free_unbound = "local"
except NameError:
    free_unbound = "free"
except BaseException:
    free_unbound = "other"
else:
    free_unbound = "none"
c = local_unbound == "local" and free_unbound == "free"

# 4. eval 的隐式命名空间含自由变量（解引用后）
def eval_implicit_f(x):
    def g():
        x
        return eval("x + 1")
    return g()

d = eval_implicit_f(4) == 5

# 5. 含 freevar 的 code 对象不能直接 eval／exec
def closure_code_f(x):
    return lambda: x

closure_code = closure_code_f(1).__code__
try:
    eval(closure_code)
except TypeError:
    eval_code_error = True
else:
    eval_code_error = False
try:
    exec(closure_code, {})
except TypeError:
    exec_code_error = True
else:
    exec_code_error = False
e = eval_code_error and exec_code_error

# 6. exec 分离命名空间：global 声明只影响自己的函数，不泄漏给兄弟函数
exec_globals = {}
exec_locals = {}
exec("""
def f():
    y = 1
    def g():
        global y
        return y
    def h():
        return y + 1
    return g, h
y = 9
g, h = f()
result9 = g()
result2 = h()
""", exec_globals, exec_locals)
f = (
    exec_globals.get("y") == 9
    and exec_locals.get("result9") == 9
    and exec_locals.get("result2") == 2
)

# 7. exec 分离命名空间：嵌套 global 传播到模块级赋值与更深函数
exec_globals2 = {}
exec_locals2 = {}
exec("""
x = 7
def f():
    x = 1
    def g():
        global x
        def i():
            def h():
                return x
            return h()
        return i()
    return g()
result = f()
""", exec_globals2, exec_locals2)
g = exec_globals2.get("x") == 7 and exec_locals2.get("result") == 7

# 8. 类体的 x=12 落 class Namespace；方法仍捕获外层同名局部
def class_local_f(x):
    class C:
        x = 12
        def m(self):
            return x
        locals()
    return C

C = class_local_f(1)
h = C.x == 12 and C.m(C) == 1

# 9. 类体的只读自由变量先查 class Namespace，再退闭包
def class_namespace_f():
    x = 42
    class X:
        locals()["x"] = 43
        y = x
    return X

X = class_namespace_f()
i = X.y == 43

# 10. 类体的 global 声明不泄漏到方法：方法仍捕获外层函数参数
x = 0
def class_global_f(x):
    class Foo:
        global x
        def __call__(self, y):
            return x + y
    return Foo()

j = class_global_f(6)(2) == 8

# 11. 函数里的 global 增强赋值走 LOAD_GLOBAL／STORE_GLOBAL
gx = 1
def global_aug_f():
    global gx
    gx += 2

global_aug_f()
k = gx == 3

# 12. 类体 nonlocal 的 del 删外层 cell（不是 class Namespace 的 DELETE_NAME）
def class_nonlocal_del_f():
    x = 1
    class C:
        nonlocal x
        del x
    try:
        return x
    except NameError:
        return "deleted"

l = class_nonlocal_del_f() == "deleted"

# 13. 函数里的 global for 目标写全局（单目标与元组目标）
def global_for_target_f():
    global gfor
    for gfor in [1, 2]:
        pass
    return gfor

def global_for_read_f():
    return gfor

m = global_for_target_f() == 2 and global_for_read_f() == 2

def global_for_tuple_f():
    global ga, gb
    for ga, gb in [(3, 4)]:
        pass
    return ga, gb

def global_for_tuple_read_f():
    return ga, gb

n = global_for_tuple_f() == (3, 4) and global_for_tuple_read_f() == (3, 4)
