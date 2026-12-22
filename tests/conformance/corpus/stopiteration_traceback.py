# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 生成器耗尽时 StopIteration 的 __traceback__（直接 next 与 exec 内 next）。
def generator():
    yield 1

g = generator()
next(g)

def direct():
    try:
        next(g)
    except StopIteration as error:
        return error.__traceback__ is not None
    return False

def via_exec():
    try:
        exec(compile('next(g)', '<probe>', 'exec'), globals())
    except StopIteration as error:
        return error.__traceback__ is not None
    return False

a = direct()
b = via_exec()
