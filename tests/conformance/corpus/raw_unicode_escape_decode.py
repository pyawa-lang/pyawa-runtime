# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# raw-unicode-escape 只解 \u/\U；其他反斜杠对原样保留；错误处理四档。
import codecs

a = codecs.raw_unicode_escape_decode(r"\u1234") == ("\u1234", 6)
b = codecs.raw_unicode_escape_decode(br"\n") == ("\\n", 2)
c = codecs.raw_unicode_escape_decode(br"\u12", "ignore") == ("", 4)
d = codecs.raw_unicode_escape_decode(br"\U00110000", "replace") == ("\ufffd", 10)
e = codecs.raw_unicode_escape_decode("é") == ("Ã©", 2)
try:
    codecs.raw_unicode_escape_decode(br"\u12")
except UnicodeDecodeError:
    f = True
else:
    f = False
