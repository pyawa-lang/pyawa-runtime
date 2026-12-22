# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 惰性 enumerate、内建迭代器的 __length_hint__，以及 pickle 对自定义 __reduce__ 的调用。
import pickle
from operator import length_hint

it = iter([1, 2, 3])
a = (length_hint(it) == 3 and it.__length_hint__() == 3
     and type(it).__length_hint__(it) == 3)
b = next(it) == 1 and length_hint(it) == 2

enum1 = enumerate('abc')
c = type(enum1).__name__ == 'enumerate' and iter(enum1) is enum1
d = next(enum1) == (0, 'a') and list(enum1) == [(1, 'b'), (2, 'c')]

inner = iter('xyz')
enum2 = enumerate(inner)
first = next(enum2)
e = first == (0, 'x') and next(inner) == 'y'
f = list(enumerate('ab', 5)) == [(5, 'a'), (6, 'b')]

class Hinted:
    def __length_hint__(self):
        return 5
g = length_hint(Hinted()) == 5

class HintedWithLenError:
    def __len__(self):
        raise TypeError('no len')
    def __length_hint__(self):
        return 4
h = length_hint(HintedWithLenError()) == 4

class NotImplementedHint:
    def __length_hint__(self):
        return NotImplemented
i = length_hint(NotImplementedHint(), 7) == 7

class ReduceMe:
    __slots__ = ('x',)
    def __init__(self):
        self.x = 1
    def __reduce__(self):
        return (ReduceMe, ())
obj = ReduceMe()
j = obj.__reduce_ex__(2) == (ReduceMe, ())
restored = pickle.loads(pickle.dumps(obj, 2))
k = type(restored) is ReduceMe and restored.x == 1
