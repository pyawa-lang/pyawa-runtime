# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# compile() 诊断（code 对象相等／不完整输入／SyntaxWarning），以及 `return` 同时跨
# `with` 与 `except`、循环尾无 else `if` 中 `or` 真极性的词法／语义回归。
import warnings

code_a = compile("a = 1\n", "<x>", "exec")
code_b = compile("a = 1\n", "<x>", "exec")
code_c = compile("a = 2\n", "<x>", "exec")
a = code_a == code_b and code_a != code_c


def compile_kind(src, mode="single"):
    try:
        compile(src, "<x>", mode, 0x4200)
    except SyntaxError as error:
        return type(error).__name__
    return "ok"


b = (
    compile_kind("if 1:") == "_IncompleteInputError"
    and compile_kind("x = (") == "_IncompleteInputError"
    and compile_kind("x = )") == "SyntaxError"
    and compile_kind("if 1: pass", "exec") == "ok"
)

with warnings.catch_warnings(record=True) as recorded:
    warnings.simplefilter("always")
    compile(r"'\e' is 0", "<x>", "exec")
c = len(recorded) == 2 and all(
    issubclass(type(item.message), SyntaxWarning) for item in recorded
)

warning_as_error = False
try:
    with warnings.catch_warnings():
        warnings.simplefilter("error", SyntaxWarning)
        compile("1 is 1", "<x>", "exec")
except SyntaxError:
    warning_as_error = True
d = warning_as_error

with warnings.catch_warnings(record=True) as recorded2:
    warnings.simplefilter("always")
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", SyntaxWarning)
        compile("1 is 1", "<x>", "exec", 0x4200)
    compile("1 is 1", "<x>", "exec")
e = len(recorded2) == 1

events = []


class CM:
    def __init__(self, name):
        self.name = name

    def __enter__(self):
        events.append("enter-" + self.name)
        return self

    def __exit__(self, *exc):
        events.append("exit-" + self.name)
        return False


def return_in_with_inside_except(value):
    try:
        raise ValueError
    except ValueError:
        with CM("inner"):
            return value


events.clear()
f = return_in_with_inside_except(7) == 7 and events == [
    "enter-inner",
    "exit-inner",
]


def return_in_except_inside_with(value):
    with CM("outer"):
        try:
            raise ValueError
        except ValueError:
            return value


events.clear()
g = return_in_except_inside_with(9) == 9 and events == [
    "enter-outer",
    "exit-outer",
]

hits = 0
for item in [1]:
    flag = True
    if flag or item == 0:
        hits += 1
h = hits == 1

hits_mixed = 0
for item in [1]:
    ok = True
    if ok and (flag or item == 0):
        hits_mixed += 1
i = hits_mixed == 1

import codeop

j = codeop.compile_command("if 1:") is None and codeop.compile_command("1 + 1") is not None
