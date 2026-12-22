# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 52：complex.__format__、z 负零强制、显式 fill 后的前导 0、非有限 % 与 surrogate 路径。
import sys


def error(call):
    try:
        call()
    except Exception as problem:
        return type(problem).__name__ + "|" + str(problem)
    return "ok"


a = (
    format(0j, "\u2007<4") == "0j\u2007\u2007"
    and format(1 + 2j, "\u2007<8") == "(1+2j)\u2007\u2007"
    and format(1 + 2j, "\u2007>8") == "\u2007\u2007(1+2j)"
    and format(0j, "\u2007>4") == "\u2007\u20070j"
    and format(1 + 2j, "\u2007^8") == "\u2007(1+2j)\u2007"
    and format(0j, "\u2007^4") == "\u20070j\u2007"
)
b = (
    format(complex(1.2), ".0f") == "1+0j"
    and format(complex(1.2), ".3f") == "1.200+0.000j"
    and error(lambda: format(complex(1.2), ".%sf" % (sys.maxsize + 1)))
    == "ValueError|Too many decimal digits in format string"
    and error(lambda: format(1 + 2j, "%M"))
    == "ValueError|Invalid format specifier '%M' for object of type 'complex'"
)
c = (
    format(1 + 2j, "+") == "(+1+2j)"
    and format(1 + 2j, "#") == "(1.+2.j)"
    and format(1234567 + 2345678j, ",") == "(1,234,567+2,345,678j)"
    and format(1234567 + 2345678j, ".2") == "(1.2e+06+2.3e+06j)"
    and format(1 + 2j, "#.2") == "(1.0+2.0j)"
    and format(0j, "+") == "+0j"
    and format(complex(0.0, -0.0), "") == "-0j"
    and format(complex(-0.0, -0.0), "") == "(-0-0j)"
)
d = (
    error(lambda: format(1 + 2j, "010"))
    == "ValueError|Zero padding is not allowed in complex format specifier"
    and error(lambda: format(1 + 2j, "0>10"))
    == "ValueError|Zero padding is not allowed in complex format specifier"
    and error(lambda: format(1 + 2j, "=10"))
    == "ValueError|'=' alignment flag is not allowed in complex format specifier"
    and format(1 + 2j, "z>010.1f") == "zz1.0+2.0j"
    and format(1 + 2j, "z>06.1f") == "1.0+2.0j"
    and format(5, "z>05") == "zzzz5"
)
e = (
    format(-0.0, "z") == "0.0"
    and format(-0.0, "z.1f") == "0.0"
    and format(-0.001, "z.2f") == "0.00"
    and format(-0.001, "z.2e") == "-1.00e-03"
    and format(-0.001, "z.2g") == "-0.001"
    and format(-0.001, "z.2%") == "-0.10%"
    and format(-0.0, "z6.1f") == "   0.0"
    and format(-0.0, "z>z6.1f") == "zzz0.0"
    and format(-0.0, "z>6.1f") == "zz-0.0"
    and format(-0.0, "+z.0f") == "+0"
    and format(-0.0, " z.0f") == " 0"
)
f = (
    error(lambda: format(0, "z"))
    == "ValueError|Negative zero coercion (z) not allowed in integer format specifier"
    and error(lambda: format(0, "zd"))
    == "ValueError|Negative zero coercion (z) not allowed in integer format specifier"
    and error(lambda: format(0, "z+f"))
    == "ValueError|Invalid format specifier 'z+f' for object of type 'int'"
    and error(lambda: format(0, "fz"))
    == "ValueError|Invalid format specifier 'fz' for object of type 'int'"
    and error(lambda: format("x", "z"))
    == "ValueError|Negative zero coercion (z) not allowed in string format specifier"
    and error(lambda: format("x", "zs"))
    == "ValueError|Negative zero coercion (z) not allowed in string format specifier"
    and error(lambda: format("x", "zd"))
    == "ValueError|Unknown format code 'd' for object of type 'str'"
    and format(0, "z.1f") == "0.0"
)
g = (
    format(0j, "z.1f") == "0.0+0.0j"
    and format(complex(-0.0, -0.0), "z.1f") == "0.0+0.0j"
    and format(complex(0, 0.01), "z.1f") == "0.0+0.0j"
    and format(complex(0, -0.01), "z.1f") == "0.0+0.0j"
    and format(complex(-0.0, -0.0), "z") == "(0+0j)"
    and format(complex(0.0, -0.0), "z") == "0j"
)
s = "\ud800"
h = (
    format(1.2, "z.2g") == "1.2"
    and format(-0.001, "z.2g") == "-0.001"
    and format(float("inf"), "z.2%") == "inf%"
    and format(float("-inf"), "z.2%") == "-inf%"
    and format(float("nan"), "z.2%") == "nan%"
    and error(lambda: f"{s:z}")
    == "ValueError|Negative zero coercion (z) not allowed in string format specifier"
    and error(lambda: "{:z}".format(s))
    == "ValueError|Negative zero coercion (z) not allowed in string format specifier"
    and error(lambda: f"{s:zd}")
    == "ValueError|Unknown format code 'd' for object of type 'str'"
)
