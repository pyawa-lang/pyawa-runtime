# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# sys._getframemodulename：普通调用帧、模块帧与越界。
import sys

def inner():
    return (
        sys._getframemodulename(0),
        sys._getframemodulename(1),
        sys._getframemodulename(2),
        sys._getframemodulename(3),
    )

def outer():
    return inner()

values = outer()
a = values[0] == __name__
b = values[1] == __name__
c = values[2] == __name__
d = values[3] is None
e = sys._getframemodulename(99) is None
