# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 57：with／for／推导式目标不得是硬关键字（如 None）—— 编译期应报 SyntaxError。
def rejects(source, mode):
    try:
        compile(source, "", mode)
    except SyntaxError:
        return True
    return False


a = rejects("with mock as None:\n  pass", "single")
b = rejects("with mock as (None):\n  pass", "single")
c = rejects("with mock as None,:\n  pass", "single")
d = rejects("with mock as (None,):\n  pass", "single")
e = rejects("with mock as (foo, None, bar):\n  pass", "single")
f = rejects("for None in []:\n  pass", "exec")
g = rejects("[x for None in []]", "exec")
h = (
    not rejects("with mock as ok:\n  pass", "exec")
    and not rejects("for ok in []:\n  pass", "exec")
    and not rejects("[x for ok in []]", "exec")
)
