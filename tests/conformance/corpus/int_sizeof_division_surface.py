# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 55：int 非 2 次幂 base 的位数上限、正确舍入的真除法（含硬用例/次正规/溢出/负零）、
# 以及 int.__sizeof__ 与实现自报的 sys.int_info 自洽性。
import sys


def raises(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__
    return "ok"


maxdigits = sys.get_int_max_str_digits()
base = 2 ** sys.int_info.bits_per_digit


class MyInt(int):
    pass


a = (
    int("1" * (maxdigits + 1), 2) > 0
    and int("2" * maxdigits, 3) > 0
    and raises(lambda: int("2" * (maxdigits + 1), 3)) == "ValueError"
    and int("0x" + "f" * (maxdigits + 1), 0) > 0
)
b = (
    repr(
        13255342817280
        / 28024915334163757558282896863799222515604089279348459158348884344897731355
    )
    == "4.7298422347492634e-61"
)
c = (
    repr(1 / (1 << 40000)) == "0.0"
    and repr(1 / -(1 << 40000)) == "-0.0"
    and repr((1 << 40000) / (1 << 40000)) == "1.0"
    and raises(lambda: (1 << 40000) / 1) == "OverflowError"
    and raises(lambda: 1 / 0) == "ZeroDivisionError"
)
d = (
    repr(1 / 3) == "0.3333333333333333"
    and repr(2 / 4) == "0.5"
    and repr(-1 / 2) == "-0.5"
    and repr(0 / -3) == "-0.0"
    and repr(7 / 2) == "3.5"
)
e = (
    int.__itemsize__ == sys.int_info.sizeof_digit
    and int.__sizeof__(0) == int.__basicsize__ + int.__itemsize__
    and (0).__sizeof__() == int.__basicsize__ + int.__itemsize__
    and (base - 1).__sizeof__() == int.__basicsize__ + int.__itemsize__
    and base.__sizeof__() == int.__basicsize__ + 2 * int.__itemsize__
    and (base * base - 1).__sizeof__() == int.__basicsize__ + 2 * int.__itemsize__
    and (base * base).__sizeof__() == int.__basicsize__ + 3 * int.__itemsize__
)
f = (
    MyInt.__itemsize__ == int.__itemsize__
    and MyInt.__basicsize__ == int.__basicsize__
    and MyInt(0).__sizeof__() == int.__basicsize__ + int.__itemsize__
    and MyInt(base).__sizeof__() == int.__basicsize__ + 2 * int.__itemsize__
)
