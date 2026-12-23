# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 47：空目标、`UNPACK_SEQUENCE` 的有界消费／错误报文（精确 tuple/list/dict 带
# `got N`，其余不带）、迭代器余量，以及 >255 项目标的 `EXTENDED_ARG` 与栈上界。
class Seq:
    def __getitem__(self, i):
        if 0 <= i < 3:
            return i
        raise IndexError


class LengthTooLong:
    def __init__(self):
        self.len_called = False

    def __len__(self):
        self.len_called = True
        return 5

    def __getitem__(self, i):
        return i * 2


def message(fn):
    try:
        fn()
    except Exception as error:
        return type(error).__name__ + "|" + str(error)
    return "no error"


def unpack_tuple2():
    a, b = (1, 2, 3)


def unpack_list2():
    a, b = [1, 2, 3]


def unpack_list3_too_few():
    a, b, c = [1, 2]


def unpack_dict3():
    a, b, c = {1: 1, 2: 2, 3: 3, 4: 4}


def unpack_empty_list():
    () = [42]


def unpack_seq2():
    a, b = Seq()


def unpack_seq4():
    a, b, c, d = Seq()


a = True
() = []
[] = ()
[] = []
() = ()
b = (
    message(unpack_tuple2) == "ValueError|too many values to unpack (expected 2, got 3)"
    and message(unpack_list2) == "ValueError|too many values to unpack (expected 2, got 3)"
    and message(unpack_list3_too_few) == "ValueError|not enough values to unpack (expected 3, got 2)"
    and message(unpack_dict3) == "ValueError|too many values to unpack (expected 3, got 4)"
    and message(unpack_empty_list) == "ValueError|too many values to unpack (expected 0, got 1)"
)
c = (
    message(unpack_seq2) == "ValueError|too many values to unpack (expected 2)"
    and message(unpack_seq4) == "ValueError|not enough values to unpack (expected 4, got 3)"
)
iterator = iter(range(100))
try:
    x, y, z = iterator
except ValueError:
    pass
d = next(iterator) == 4
thing = LengthTooLong()
try:
    x, y, z = thing
except ValueError as error:
    e = str(error) == "too many values to unpack (expected 3)" and not thing.len_called
else:
    e = False
target = "(" + "y," * 400 + ")"
source = "def unpack_400(x):\n    " + target + " = x\n    return y\n"
namespace = {}
exec(source, namespace)
f = namespace["unpack_400"](range(400)) == 399
