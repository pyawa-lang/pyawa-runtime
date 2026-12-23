# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 66：set/frozenset 的 __reduce__/__reduce_ex__ 形状、deepcopy 与子类 pickle。
import copy
import pickle


class S(set):
    pass


class Tracer:
    def __init__(self, value):
        self.value = value

    def __hash__(self):
        return self.value

    def __deepcopy__(self, memo=None):
        return Tracer(self.value + 1)


base = {1, 2}
red = base.__reduce__()
a = (
    red[0] is set
    and isinstance(red[1], tuple)
    and len(red[1]) == 1
    and sorted(red[1][0]) == [1, 2]
    and red[2] is None
    and isinstance(red, tuple)
    and len(red) == 3
)
red = frozenset("ab").__reduce__()
b = (
    red[0] is frozenset
    and sorted(red[1][0]) == ["a", "b"]
    and red[2] is None
)
sub = S([1, 2])
sub.x = ["x"]
sub.z = ["z"]
red = sub.__reduce__()
c = (
    red[0] is S
    and sorted(red[1][0]) == [1, 2]
    and red[2] == {"x": ["x"], "z": ["z"]}
)
red = S([1, 2]).__reduce__()
d = red[0] is S and sorted(red[1][0]) == [1, 2] and red[2] is None
red = S([1, 2]).__reduce_ex__(4)
e = red[0] is S and sorted(red[1][0]) == [1, 2] and red[2] is None
original = Tracer(1)
source = {original}
dup = copy.deepcopy(source)
copied = next(iter(dup))
f = dup is not source and copied is not original and copied.value == 2 and len(dup) == 1
original = Tracer(1)
source = frozenset([original])
dup = copy.deepcopy(source)
copied = next(iter(dup))
g = dup is not source and copied is not original and copied.value == 2 and type(dup) is frozenset
sub = S([1, 2])
sub.x = ["x"]
sub.z = ["z"]
dup = pickle.loads(pickle.dumps(sub))
h = type(dup) is S and dup == sub and dup.x == ["x"] and dup.z == ["z"]
