# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# _opcode 的可见面：特化统计为 None、未定义 opcode 报 ValueError。
import _opcode
import dis

a = _opcode.get_specialization_stats() is None
b = _opcode.stack_effect(dis.opmap['POP_TOP']) == -1
c = _opcode.stack_effect(dis.opmap['BUILD_SLICE'], 2) == -1

def rejects(code):
    try:
        _opcode.stack_effect(code)
    except ValueError:
        return True
    return False

d = rejects(30000)
e = rejects(231)
f = rejects(232)
g = rejects(233)
h = rejects(-1)
