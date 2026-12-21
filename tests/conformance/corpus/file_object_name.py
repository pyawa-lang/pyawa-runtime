# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# `open()` 返回的文件对象必须暴露 `.name`（configparser 的错误记录靠它区分文件）。
import os

f = open(os.devnull, "w")
print(f.name)
f.close()
