# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# bytes.join 走迭代器协议，接受生成器／任意可迭代对象。
a = b','.join(iter([b'a', b'b'])) == b'a,b'
b = b''.join(x for x in [b'a', b'b']) == b'ab'
try:
    b','.join(None)
except TypeError:
    c = True
else:
    c = False
try:
    b','.join([b'a', 'b'])
except TypeError:
    d = True
else:
    d = False
