# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 48：`compile(..., "single")` 的顶层结构校验（空源码／多条顶层语句／无末尾换行的
# 行内复合语句，以及 `ALLOW_INCOMPLETE_INPUT` 下的 `_IncompleteInputError` 分类）。
def kind(src, flags=0):
    try:
        compile(src, "<x>", "single", flags)
    except SyntaxError as error:
        return type(error).__name__
    return "ok"


a = all(
    kind(src) == "SyntaxError"
    for src in [
        "1\n2",
        "a = 13\nb = 187",
        "del x\ndel y",
        "f()\ng()",
        "f()\n# blah\nblah()",
        "f()\nxy # blah\nblah()",
        "x = 5 # comment\nx = 6\n",
        "c = '''\nd=1\n'''\na = 1\n\nb = 2\n",
    ]
) and kind("1\n2", 0x4200) == "SyntaxError"
b = (
    kind("") == "SyntaxError"
    and kind("", 0x4000) == "_IncompleteInputError"
    and kind("# c\n") == "SyntaxError"
    and kind("# c\n", 0x4000) == "_IncompleteInputError"
    and kind("", 0x4200) == "_IncompleteInputError"
)
c = (
    kind("def f(): pass") == "SyntaxError"
    and kind("def f(): pass", 0x4000) == "_IncompleteInputError"
    and kind("if 1: pass") == "SyntaxError"
    and kind("if 1: pass", 0x4200) == "_IncompleteInputError"
)
d = (
    kind("if 1:\n    pass") == "ok"
    and kind("if 1:\n    pass", 0x4000) == "ok"
    and kind("if 1:\n    pass", 0x4200) == "_IncompleteInputError"
    and kind("def f():\n    pass") == "ok"
)
e = (
    kind("1") == "ok"
    and kind("1; 2") == "ok"
    and kind("1\n") == "ok"
    and kind("def f(): pass\n") == "ok"
    and kind("if 1: pass\n") == "ok"
)
