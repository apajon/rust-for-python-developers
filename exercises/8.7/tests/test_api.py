import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.7"


def test_subscribe():
    s = native.Signal()
    log = []
    s.emit(1)
    s.on(log.append)
    with pytest.raises(TypeError):
        s.on(42)
    s.emit(2)
    s.clear()
    s.emit(3)
    assert log == [2]


def test_reentrant_clear():
    s = native.Signal()
    log = []

    def handler(x):
        log.append(x)
        s.clear()

    s.on(handler)
    s.emit(7)
    s.emit(8)
    assert log == [7]


def test_error():
    s = native.Signal()
    error = ValueError("sensor")

    def fail(x):
        raise error

    s.on(fail)
    with pytest.raises(ValueError) as info:
        s.emit(1)
    assert info.value is error
    log = []
    s.on(log.append)
    s.emit(4)
    assert log == [4]
    s.clear()


def test_replace_during_delivery():
    signal = native.Signal()
    seen = []

    def first(n):
        seen.append(-n)
        signal.on(seen.append)

    signal.on(first)
    signal.emit(7)
    signal.emit(8)
    assert seen == [-7, 8]
    signal.clear()
