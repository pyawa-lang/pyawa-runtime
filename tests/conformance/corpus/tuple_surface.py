# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# tuple 方法/构造/重复与 iter()/reversed() 迭代器释放语义。
class AlwaysEq:
    def __eq__(self, other):
        return True
    def __ne__(self, other):
        return False

class NeverEq:
    def __eq__(self, other):
        return False
    def __ne__(self, other):
        return True

a = (not (AlwaysEq() in (NeverEq(),)) and 0 in (AlwaysEq(),)
     and (0, 1, 2, 1).count(AlwaysEq()) == 4
     and (AlwaysEq(), AlwaysEq()).index(1) == 0)

b = (1, 2).__contains__(2) is True and (1, 2).__contains__(3) is False

def tuple_identity():
    value = (0, 1, 2, 3)
    return tuple(value) is value

class SubTuple(tuple):
    pass

sub = SubTuple([0, 1])
repeated = sub * 1
c = tuple_identity() and type(repeated) is tuple and repeated is not sub and tuple() is tuple()

def keyword_error():
    try:
        tuple(sequence=())
    except TypeError as error:
        return str(error)
    return ''

def extra_argument_error():
    try:
        tuple([1], 2)
    except TypeError as error:
        return str(error)
    return ''

d = keyword_error()
e = extra_argument_error()

class WithInit(tuple):
    def __init__(self, arg, newarg=None):
        self.newarg = newarg

with_init = WithInit([1, 2], newarg=3)
f = type(with_init) is WithInit and list(with_init) == [1, 2] and with_init.newarg == 3

span = (-2, -1, 0, 0, 1, 2)
g = span.index(0, -4 * (2**63 - 1), 4 * (2**63 - 1)) == 2

import gc

def reversed_cycle_collected():
    done = False
    class Box:
        def __len__(self):
            return 0
        def __getitem__(self, index):
            raise IndexError
        def __del__(self):
            nonlocal done
            done = True
    def make():
        box = Box()
        iterator = reversed(box)
        box.iterator = iterator
    make()
    gc.collect()
    return done

h = reversed_cycle_collected()
