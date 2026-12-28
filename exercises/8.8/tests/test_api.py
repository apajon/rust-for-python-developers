import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.8"


def test_distribution():
    from importlib.metadata import version
    assert version("atelier-native") == "0.8.8"
    assert native.norm(3, 4) == 5


def test_meter():
    m = native.Meter(1)
    m.set(3)
    with pytest.raises(ValueError):
        m.set(float("nan"))
    assert m.value == 3
    m.reset()
    assert m.value == 0


def test_signal():
    s = native.Signal()
    log = []
    s.on(log.append)
    s.emit(8)
    s.clear()
    s.emit(9)
    assert log == [8]
