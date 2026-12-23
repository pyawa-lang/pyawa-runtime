# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 56：int() 输入面（Unicode 空白／数字、str／bytes 子类、memoryview／array、
# 原对象 repr 报错、int 子类 __int__、单参下划线校验）。
import array


def raises(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__
    return "ok"


def error(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__ + "|" + str(problem)
    return "ok"


class CustomStr(str):
    pass


class CustomBytes(bytes):
    pass


class CustomByteArray(bytearray):
    pass


class MyInt(int):
    def __int__(self):
        return 42


class BadInt(int):
    def __int__(self):
        return 42.0


class MyIndex(int):
    def __index__(self):
        return 42


a = int("\u2003-3\u2002") == -3
b = (
    int("१२३४५६७८९०1234567890") == 12345678901234567890
    and int("١٢٣٤٥٦٧٨٩٠") == 1234567890
    and int("१२३४५६७८९०1234567890", 0) == 12345678901234567890
    and int("١٢٣٤٥٦٧٨٩٠", 0) == 1234567890
    and int("१२३", 10) == 123
    and int("١٢٣", 10) == 123
    and int("११", 2) == 3
    and int("１２３", 20) == 443
)
c = (
    int(CustomStr("100")) == 100
    and int(CustomBytes(b"100")) == 100
    and int(CustomByteArray(b"100")) == 100
    and int(CustomStr("100"), 2) == 4
    and int(CustomBytes(b"100"), 2) == 4
    and int(CustomByteArray(b"100"), 2) == 4
)
d = (
    int(memoryview(b"123")[1:3]) == 23
    and int(array.array("B", b"100")) == 100
    and raises(lambda: int(memoryview(b"100"), 2)) == "TypeError"
    and raises(lambda: int(array.array("B", b"100"), 2)) == "TypeError"
)
e = (
    error(lambda: int("123\x00"))
    == "ValueError|invalid literal for int() with base 10: '123\\x00'"
    and error(lambda: int(b"123\x00"))
    == "ValueError|invalid literal for int() with base 10: b'123\\x00'"
    and error(lambda: int("123\ud800"))
    == "ValueError|invalid literal for int() with base 10: '123\\ud800'"
    and error(lambda: int(b"123\xbd"))
    == "ValueError|invalid literal for int() with base 10: b'123\\xbd'"
)
f = (
    int(MyInt(7)) == 42
    and raises(lambda: int(BadInt(7))) == "TypeError"
    and int(MyIndex(7)) == 7
)
g = (
    int("0_100") == 100
    and int("1_00") == 100
    and int(b"1_00") == 100
    and raises(lambda: int("_100")) == "ValueError"
    and raises(lambda: int("+_100")) == "ValueError"
    and raises(lambda: int("1__00")) == "ValueError"
    and raises(lambda: int("100_")) == "ValueError"
)
