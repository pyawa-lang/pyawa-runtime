# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 68：object.__reduce_ex__ 的 __getnewargs__/__getnewargs_ex__、__getstate__ 状态、
# list/dict/tuple 子类、bytearray.copy（实例/类型级）与 getstate 异常传播。
import copy
import pickle


class WithNew(int):
    def __new__(cls, value):
        obj = int.__new__(cls, value)
        obj.value = value
        return obj

    def __getnewargs__(self):
        return (self.value,)


class WithNewEx(int):
    def __new__(cls, *, value):
        obj = int.__new__(cls)
        obj.value = value
        return obj

    def __getnewargs_ex__(self):
        return ((), {"value": self.value})


class WithState:
    def __init__(self, value):
        self.value = value

    def __getstate__(self):
        return self.value

    def __setstate__(self, state):
        self.value = state


class ListSub(list):
    pass


class DictSub(dict):
    pass


class TupleSub(tuple):
    pass


class BadState:
    def __getstate__(self):
        raise ValueError("bad")


with_new = WithNew(7)
with_new_copy = copy.copy(with_new)
with_new_deep = copy.deepcopy(with_new)
a = (
    type(with_new_copy) is WithNew
    and with_new_copy.value == 7
    and with_new_copy is not with_new
    and type(with_new_deep) is WithNew
    and with_new_deep.value == 7
)
with_ex = WithNewEx(value=8)
with_ex_copy = copy.copy(with_ex)
with_ex_deep = copy.deepcopy(with_ex)
b = (
    type(with_ex_copy) is WithNewEx
    and with_ex_copy.value == 8
    and with_ex_copy is not with_ex
    and type(with_ex_deep) is WithNewEx
    and with_ex_deep.value == 8
)
with_state = WithState([1])
state_copy = copy.copy(with_state)
state_deep = copy.deepcopy(with_state)
c = (
    type(state_copy) is WithState
    and state_copy.value == [1]
    and state_copy is not with_state
    and state_copy.value is with_state.value
    and state_deep.value == [1]
    and state_deep.value is not with_state.value
)
lst = ListSub([1, 2])
lst.attr = [3]
lst_copy = copy.copy(lst)
lst_deep = copy.deepcopy(lst)
d = (
    type(lst_copy) is ListSub
    and list(lst_copy) == [1, 2]
    and lst_copy.attr == [3]
    and lst_copy.attr is lst.attr
    and lst_deep.attr == [3]
    and lst_deep.attr is not lst.attr
)
dct = DictSub({"a": 1})
dct.attr = [2]
dct_copy = copy.copy(dct)
dct_deep = copy.deepcopy(dct)
e = (
    type(dct_copy) is DictSub
    and dct_copy == {"a": 1}
    and dct_copy.attr == [2]
    and dct_copy.attr is dct.attr
    and dct_deep.attr == [2]
    and dct_deep.attr is not dct.attr
)
tup = TupleSub([1, 2, 3])
tup_copy = copy.copy(tup)
tup_deep = copy.deepcopy(tup)
f = (
    type(tup_copy) is TupleSub
    and tuple(tup_copy) == (1, 2, 3)
    and tuple(tup_deep) == (1, 2, 3)
)
ba = bytearray(b"abc")
ba_copy = copy.copy(ba)
ba_instance = ba.copy()
g = (
    type(ba_copy) is bytearray
    and ba_copy == ba
    and ba_copy is not ba
    and type(ba_instance) is bytearray
    and ba_instance == ba
    and ba_instance is not ba
)
bad_raised = False
try:
    copy.copy(BadState())
except ValueError:
    bad_raised = True
h = bad_raised

state_p0 = pickle.loads(pickle.dumps(with_state, protocol=0))
state_p1 = pickle.loads(pickle.dumps(with_state, protocol=1))
tup_p0 = pickle.loads(pickle.dumps(tup, protocol=0))
tup_p1 = pickle.loads(pickle.dumps(tup, protocol=1))
i = (
    type(state_p0) is WithState
    and state_p0.value == [1]
    and type(state_p1) is WithState
    and state_p1.value == [1]
    and type(tup_p0) is TupleSub
    and tuple(tup_p0) == (1, 2, 3)
    and type(tup_p1) is TupleSub
    and tuple(tup_p1) == (1, 2, 3)
)
