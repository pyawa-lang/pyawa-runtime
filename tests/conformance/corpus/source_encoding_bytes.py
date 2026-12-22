# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# PEP 263 源码字节解码（compile/exec bytes）与 ImportError name/path 关键字。
source = b'# coding: latin-1\n' + b'value = "' + bytes([0xC7]) + b'"\n'
code = compile(source, '<dummy>', 'exec')
namespace = {}
exec(code, namespace)
a = namespace['value'] == 'Ç'

namespace = {}
exec(b'answer = 40 + 2\n', namespace)
b = namespace['answer'] == 42

namespace = {}
exec(b'value = ascii("""\r\n""")\n', namespace)
c = namespace['value'] == "'\\n'"

error = ImportError('message', name='mod', path='path')
d = error.args == ('message',) and error.name == 'mod' and error.path == 'path'

def rejects_non_utf8():
    try:
        compile(b'\xff', '<x>', 'exec')
    except SyntaxError:
        return True
    return False

e = rejects_non_utf8()

def rejects_null():
    try:
        compile(b'a\x00b', '<x>', 'exec')
    except SyntaxError:
        return True
    return False

f = rejects_null()
