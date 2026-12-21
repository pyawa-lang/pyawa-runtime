# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# `enumerate` 的 `iterable`／`start` 关键字，以及超出 i64 的 start。
print(list(enumerate(['a', 'b'], start=1)))
print(list(enumerate(iterable=['x'], start=5)))
print(list(enumerate(['y'], start=9223372036854775808)))
print(list(enumerate(iterable=['z'])))
