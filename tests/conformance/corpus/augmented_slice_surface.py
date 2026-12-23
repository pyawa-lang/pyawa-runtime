# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# 增强赋值的下标目标（round 45）：动态两段／三段切片应走切片专用路径，
# 不能把切片字面量当普通表达式；普通下标与属性目标保持原语义。
def dynamic_two():
    x = list(range(6))
    a, b = 1, 3
    x[a:b] += [10, 20]
    return x


def dynamic_open_and_step():
    x = list(range(5))
    a = 1
    x[a:] += [9]
    x[:a] += [8]
    y = list(range(6))
    lo, hi, step = 1, 5, 2
    y[lo:hi:step] += []
    return x, y


def generic_targets():
    x = [0, 0]
    i = 1
    x[i] += 5
    class Box:
        pass
    box = Box()
    box.value = 1
    box.value += 5
    return x, box.value


class RecordingSequence:
    def __init__(self):
        self.data = [0, 1, 2, 3, 4, 5]
        self.gets = []
        self.sets = []

    def __getitem__(self, key):
        self.gets.append(type(key).__name__)
        return self.data[key]

    def __setitem__(self, key, value):
        self.sets.append(type(key).__name__)
        self.data[key] = value


a = dynamic_two() == [0, 1, 2, 10, 20, 3, 4, 5]
open_result, step_result = dynamic_open_and_step()
b = open_result == [0, 8, 1, 2, 3, 4, 9] and step_result == [0, 1, 2, 3, 4, 5]
x, value = generic_targets()
c = x == [0, 5] and value == 6
record = RecordingSequence()
lo, hi, step = 1, 3, 2
record[lo:hi] += [10, 20]
record[lo:hi:step] += []
d = (
    record.data == [0, 1, 2, 10, 20, 3, 4, 5]
    and record.gets == ["slice", "slice"]
    and record.sets == ["slice", "slice"]
)
