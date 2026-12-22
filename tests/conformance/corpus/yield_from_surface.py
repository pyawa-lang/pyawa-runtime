# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# yield from 的 PEP 380 委托：StopIteration.value、send/throw/close 属性探测、非生成器委托与 f_lasti。
import sys

captured = []

class StopIt:
    def __iter__(self):
        return self

    def __next__(self):
        raise StopIteration(42)

def stop_gen():
    captured.append((yield from StopIt()))

list(stop_gen())
a = captured == [42]

throw_args = []

class ThrowIt:
    def __iter__(self):
        return self

    def __next__(self):
        return 1

    def throw(self, *args):
        throw_args.append(args)
        return 7

def throw_gen():
    yield from ThrowIt()

throw_iterator = throw_gen()
next(throw_iterator)
b = (
    throw_iterator.throw(ValueError) == 7
    and throw_args == [(ValueError,)]
    and next(throw_iterator) == 1
)

close_running = []

class CloseIt:
    def __iter__(self):
        return self

    def __next__(self):
        return 1

    def close(self_):
        close_running.append(close_iterator.gi_running)

def close_gen():
    yield from CloseIt()

close_iterator = close_gen()
next(close_iterator)
close_iterator.close()
c = close_running == [True]

class BrokenIt:
    def __iter__(self):
        return self

    def __next__(self):
        return 1

    def __getattr__(self, name):
        raise ZeroDivisionError(name)

def broken_gen():
    yield from BrokenIt()

send_iterator = broken_gen()
next(send_iterator)
send_error = False
try:
    send_iterator.send(1)
except ZeroDivisionError:
    send_error = True
d = send_error

throw_iterator = broken_gen()
next(throw_iterator)
throw_error = False
try:
    throw_iterator.throw(AttributeError)
except ZeroDivisionError:
    throw_error = True
e = throw_error

old_hook = sys.unraisablehook
unraisable = []

def capture_hook(args):
    unraisable.append(args)

sys.unraisablehook = capture_hook
close_iterator = broken_gen()
next(close_iterator)
close_ok = False
try:
    close_iterator.close()
    close_ok = True
finally:
    sys.unraisablehook = old_hook
f = (
    close_ok
    and len(unraisable) == 1
    and unraisable[0].exc_type is ZeroDivisionError
)

genexit_closed = []

class GenExitIt:
    def __iter__(self):
        return self

    def __next__(self):
        return 1

    def close(self_):
        genexit_closed.append(True)

def genexit_gen():
    yield from GenExitIt()

genexit_iterator = genexit_gen()
next(genexit_iterator)
genexit_error = False
try:
    genexit_iterator.throw(GeneratorExit)
except GeneratorExit:
    genexit_error = True
g = genexit_error and genexit_closed == [True]

h = isinstance(sys._getframe().f_lasti, int)

class MyErr(Exception):
    pass

def chain_one():
    try:
        yield 0
    except MyErr:
        pass
    yield from chain_two()
    try:
        yield 3
    except MyErr:
        pass

def chain_two():
    try:
        yield 1
    except MyErr:
        pass
    try:
        yield from chain_generator
    except ValueError:
        pass
    try:
        yield 2
    except MyErr:
        pass

chain_generator = chain_one()
chain_results = [next(chain_generator)]
try:
    while True:
        chain_results.append(chain_generator.throw(MyErr))
except StopIteration:
    pass
i = chain_results == [0, 1, 2, 3]
