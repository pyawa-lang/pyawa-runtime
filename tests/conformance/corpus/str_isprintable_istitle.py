# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# **`str.isprintable` 与 `str.istitle`**（第 350 轮）：`Lib/` 里常用，先前一律 AttributeError。
# `istitle` 的口径照参照实测：**无大小写的字符（含数字）一律清掉"上一个有大小写"** ⇒
#   `"1A".istitle()` ⇒ True、`"A1b".istitle()` ⇒ False（第一版把数字当"不清"⇒ 误判 True，实测抓到）。
# round 53：`isprintable` 与 `repr` 改用参照探测生成的 Unicode 不可打印区段表
# （Cc／Cf／Cs／Co／Cn／Zl／Zp／Zs，空格例外）。

print(str("".isprintable()))
print(str("a b".isprintable()))
print(str("a\tb".isprintable()))
print(str("\n".isprintable()))
print(str("A B".istitle()))
print(str("Ab Cd".istitle()))
print(str("ab cd".istitle()))
print(str("A1b".istitle()))
print(str("1A".istitle()))
print(str("Hello World".istitle()))
print(str("".istitle()))
print(str("123".istitle()))
print(str("\u0374".isprintable()))
print(str("\u0378".isprintable()))
print(str("\u2028".isprintable()))
print(str("\u00ad".isprintable()))
print(str("\U000E0020".isprintable()))
print(str("\U0001F46F".isprintable()))
print(str("\ud800".isprintable()))
print(repr("\u0378"))
