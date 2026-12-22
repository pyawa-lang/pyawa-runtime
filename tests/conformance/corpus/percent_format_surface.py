# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 53：旧式 `%` 的 str/bytes/bytearray 语义（整数精度、大整数进制、巨量浮点精度、错误消息、
# Unicode repr 与 bytes 专用转换）。探针只返回标量。
def error(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__ + "|" + str(problem)
    return "ok"


class FakeBytes:
    def __bytes__(self):
        return b"123"


big_hex = 0x1234567890abcdef12345
big_oct = 0o12345670123456701234567012345670
large_text = "%12.*f" % (70000, 1.0)
large_bytes = b"%12.*f" % (70000, 1.0)

a = (
    "%.2d" % 1 == "01"
    and "%#.117x" % 1 == "0x" + "0" * 116 + "1"
    and "%x" % big_hex == "1234567890abcdef12345"
    and "%X" % big_hex == "1234567890ABCDEF12345"
    and "%o" % big_oct == "12345670123456701234567012345670"
    and "%#027.23x" % big_hex == "0x00001234567890abcdef12345"
)
b = (
    b"%d %s %r" % (42, b"abc", b"xyz") == b"42 abc b'xyz'"
    and (bytearray(b"%d %s") % (7, b"q")) == bytearray(b"7 q")
    and b"%x %#o %X" % (255, 8, 255) == b"ff 0o10 FF"
    and b"%5.2d|%-5d|%05d" % (7, 7, 7) == b"   07|7    |00007"
)
c = (
    b"%(x)s %(y)d" % {b"x": b"v", b"y": 3} == b"v 3"
    and b"%b" % FakeBytes() == b"123"
    and b"%s" % memoryview(b"abc") == b"abc"
    and b"%a" % "\u0544" == b"'\\u0544'"
)
d = (
    error(lambda: b"%c" % 256)
    == "OverflowError|%c arg not in range(256)"
    and error(lambda: b"%c" % b"Za")
    == "TypeError|%c requires an integer in range(256) or a single byte, not a bytes object of length 2"
    and error(lambda: b"%g" % "1")
    == "TypeError|float argument required, not str"
    and error(lambda: b"no format" % 7)
    == "TypeError|not all arguments converted during bytes formatting"
)
e = (
    error(lambda: "% %s" % 1)
    == "ValueError|unsupported format character '%' (0x25) at index 2"
    and error(lambda: b"% %s" % 1)
    == "ValueError|unsupported format character '%' (0x25) at index 2"
    and error(lambda: b"%z.1f" % 0)
    == "ValueError|unsupported format character 'z' (0x7a) at index 1"
    and error(lambda: b"%(x)s" % {b"x": "v"})
    == "TypeError|%b requires a bytes-like object, or an object that implements __bytes__, not 'str'"
)
f = (
    len(large_text) == 70002
    and large_text.startswith("1.0000")
    and len(large_bytes) == 70002
    and large_bytes.startswith(b"1.0000")
)
g = (
    "%r" % "\u0378" == "'\\u0378'"
    and "%a" % "\u0378" == "'\\u0378'"
    and "%r" % "\u0374" == "'\u0374'"
)
