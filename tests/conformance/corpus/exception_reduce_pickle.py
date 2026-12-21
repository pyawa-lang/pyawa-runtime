# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# BaseException.__reduce__ 保留 args；自定义属性进 state；traceback 不进 state。
import pickle

e = Exception('a\nb')
e.x = 1
r = pickle.loads(pickle.dumps(e))
a = r.args == ('a\nb',)
b = r.x == 1

try:
    1 / 0
except Exception as raised:
    raised.__notes__ = ['note']
    q = pickle.loads(pickle.dumps(raised))
    c = q.__notes__ == ['note']
    d = '__traceback__' not in q.__dict__
