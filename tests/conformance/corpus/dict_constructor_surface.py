# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 71：dict(iterable) 与 dict(mapping) 对物化项（pair／keys）的引用归还。
import gc
import weakref


class C:
    pass


c = C()
w = weakref.ref(c)
d = dict([(c, 1)])
del c, d
gc.collect()
a = w() is None


class M:
    def __init__(self, key):
        self._keys = [key]
        self._values = {key: 1}

    def keys(self):
        return list(self._keys)

    def __getitem__(self, key):
        return self._values[key]


c = C()
w = weakref.ref(c)
m = M(c)
d = dict(m)
del c, d, m
gc.collect()
b = w() is None
