# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 54：int 的 base 解析/关键字、from_bytes 子类与 bytes 协议、is_integer/as_integer_ratio、
# 负 ndigits 舍入、移位边界、整数格式分组/c 校验、精确 int↔float 比较、array 迭代。
import array


def error(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__ + "|" + str(problem)
    return "ok"


def raises(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__
    return "ok"


class MyIndexable:
    def __init__(self, value):
        self.value = value

    def __index__(self):
        return self.value


class MyInt(int):
    pass


class SubNew(int):
    def __new__(cls, value):
        return int.__new__(cls, value + 1)


class SubInit(int):
    def __init__(self, value):
        self.foo = "bar"


class ValidBytes:
    def __bytes__(self):
        return b"\x01"


class InvalidBytes:
    def __bytes__(self):
        return "abc"


class MissingBytes:
    pass


class RaisingBytes:
    def __bytes__(self):
        1 / 0


a = (
    int("123", 0) == 123
    and int("000", 0) == 0
    and int("0x_10", 0) == 16
    and int("0b_10", 0) == 2
    and int("1L", 22) == 43
    and error(lambda: int("010", 0))
    == "ValueError|invalid literal for int() with base 0: '010'"
    and error(lambda: int("0", base=2**234))
    == "ValueError|int() base must be >= 2 and <= 36, or 0"
)
b = (
    int("101", base=MyIndexable(2)) == 5
    and int("101", base=MyIndexable(10)) == 101
    and int("101", base=MyIndexable(36)) == 1 + 36**2
    and error(lambda: int(x="100", base=2))
    == "TypeError|int() got an unexpected keyword argument 'x'"
    and error(lambda: int(base=10)) == "TypeError|int() missing string argument"
)
c = (
    type(MyInt.from_bytes(b"\x01", "big")) is MyInt
    and MyInt.from_bytes(b"\x01", "big") == 1
    and type(MyInt(1).from_bytes(b"\x01", "big")) is MyInt
    and SubNew.from_bytes(b"\x01", "big") == 2
    and type(SubNew.from_bytes(b"\x01", "big")) is SubNew
    and SubInit.from_bytes(b"\x01", "big").foo == "bar"
)
d = (
    int.from_bytes(b"\xff\x00", "big") == 65280
    and int.from_bytes(memoryview(b"\xff\x00"), "big") == 65280
    and int.from_bytes(array.array("B", b"\xff\x00"), "big") == 65280
    and int.from_bytes([255, 0], "big") == 65280
    and int.from_bytes((255, 0), "big") == 65280
    and int.from_bytes(ValidBytes()) == 1
    and raises(lambda: int.from_bytes(InvalidBytes())) == "TypeError"
    and raises(lambda: int.from_bytes(MissingBytes())) == "TypeError"
    and raises(lambda: int.from_bytes(RaisingBytes())) == "ZeroDivisionError"
    and error(lambda: int.from_bytes("", "big"))
    == "TypeError|cannot convert 'str' object to bytes"
    and error(lambda: int.from_bytes(b"\x00", "big", True))
    == "TypeError|from_bytes() takes at most 2 positional arguments (3 given)"
)
e = (
    (-1).is_integer() is True
    and True.is_integer() is True
    and (10).as_integer_ratio() == (10, 1)
    and True.as_integer_ratio() == (1, 1)
    and type(MyInt(42).as_integer_ratio()[0]) is int
    and type(True.as_integer_ratio()[0]) is int
)
f = (
    round(-519, -1) == -520
    and round(-505, -1) == -500
    and round(150, -2) == 200
    and round(250, -2) == 200
    and round(31415926535, -12) == 0
    and round(8979323, 2**100) == 8979323
)
g = (
    error(lambda: 42 << -3) == "ValueError|negative shift count"
    and error(lambda: 42 << -(1 << 1000)) == "ValueError|negative shift count"
    and 0 << (1 << 1000) == 0
    and error(lambda: 0 << -(1 << 1000)) == "ValueError|negative shift count"
)
h = (
    format(1234567890, "_x") == "4996_02d2"
    and format(1234567890, ",d") == "1,234,567,890"
    and format(65, "c") == "A"
    and error(lambda: format(1234567890, ",x"))
    == "ValueError|Cannot specify ',' with 'x'."
    and error(lambda: format(3, ",s"))
    == "ValueError|Cannot specify ',' with 's'."
    and error(lambda: format(65, "+c"))
    == "ValueError|Sign not allowed with integer format specifier 'c'"
    and error(lambda: format(65, "#c"))
    == "ValueError|Alternate form (#) not allowed with integer format specifier 'c'"
)
i = (
    (2**53) == float(2**53)
    and (2**53 + 1) != float(2**53)
    and float(2**53) < (2**53 + 1)
    and float("inf") > (1 << 20000)
    and (1 << 20000) < float("inf")
    and float("inf") != (1 << 20000)
)
j = (
    list(array.array("B", b"abc")) == [97, 98, 99]
    and list(memoryview(b"abc")) == [97, 98, 99]
)
