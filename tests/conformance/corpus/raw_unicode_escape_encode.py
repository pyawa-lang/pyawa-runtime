# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# raw-unicode-escape 不转义反斜杠／换行／Latin-1；只转义 >U+00FF 的码点。
a = 'a\nb'.encode('raw-unicode-escape') == b'a\nb'
b = 'a\\u000ab'.encode('raw-unicode-escape') == b'a\\u000ab'
c = '€'.encode('raw-unicode-escape') == b'\\u20ac'
d = '\U0001f600'.encode('raw-unicode-escape') == b'\\U0001f600'
