# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 迭代器的类型级 __length_hint__、set/deque 迭代中变更检测与 list/bytearray 的 length hint 异常传播。
from collections import deque
from itertools import repeat
from operator import length_hint

def raises_runtime(function):
    try:
        function()
    except RuntimeError:
        return True
    return False

rep_finite = repeat(None, 10)
a = length_hint(rep_finite) == 10

rep_infinite = repeat(None)
b = length_hint(rep_infinite, 12) == 12
try:
    rep_infinite.__length_hint__()
    c = False
except TypeError:
    c = True

rev_range = reversed(range(10))
d = length_hint(rev_range) == 10
next(rev_range)
e = length_hint(rev_range) == 9

rev_range_done = reversed(range(10))
list(rev_range_done)
s = length_hint(rev_range_done) == 0

tokens = list(range(10))
rev_list = reversed(tokens)
next(rev_list)
next(rev_list)
f = length_hint(rev_list) == 8
tokens.append(10)
g = length_hint(rev_list) == 8
tokens[1:] = []
h = length_hint(rev_list) == 0 and list(rev_list) == []

mapping = dict.fromkeys(range(10))
i = length_hint(iter(mapping.values())) == 10 and length_hint(iter(mapping.items())) == 10
values_it = iter(mapping.values())
next(values_it)
j = length_hint(values_it) == 9

dqe = deque(range(10))
dqe_it = iter(dqe)
k = length_hint(dqe_it) == 10 and type(dqe_it).__name__ == "_deque_iterator"
next(dqe_it)
dqe.pop()
l = raises_runtime(lambda: next(dqe_it)) and length_hint(dqe_it) == 0

dqr = deque(range(10))
dqr_it = reversed(dqr)
m = length_hint(dqr_it) == 10 and type(dqr_it).__name__ == "_deque_reverse_iterator"
next(dqr_it)
dqr.pop()
n = raises_runtime(lambda: next(dqr_it)) and length_hint(dqr_it) == 0

dqm = deque(range(10))
dqm_it = iter(dqm)
next(dqm_it)
dqm[1] = -1
o = next(dqm_it) == -1

seen = set(range(10))
seen_it = iter(seen)
next(seen_it)
seen.pop()
p = raises_runtime(lambda: next(seen_it)) and length_hint(seen_it) == 0

class BadLen:
    def __iter__(self):
        return iter(range(10))

    def __len__(self):
        raise RuntimeError("hello")

class BadLengthHint:
    def __iter__(self):
        return iter(range(10))

    def __length_hint__(self):
        raise RuntimeError("hello")

class NoneLengthHint:
    def __iter__(self):
        return iter(range(10))

    def __length_hint__(self):
        return NotImplemented

q = (
    raises_runtime(lambda: list(BadLen()))
    and raises_runtime(lambda: list(BadLengthHint()))
    and raises_runtime(lambda: [].extend(BadLen()))
    and raises_runtime(lambda: [].extend(BadLengthHint()))
    and raises_runtime(lambda: bytearray().extend(BadLen()))
    and raises_runtime(lambda: bytearray().extend(BadLengthHint()))
)
r = list(NoneLengthHint()) == list(range(10))
