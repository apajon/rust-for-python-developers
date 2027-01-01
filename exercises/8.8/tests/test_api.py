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


def test_accepted_samples():
    meter = native.Meter(0.0)
    signal = native.Signal()
    seen = []
    signal.on(seen.append)
    for x in (4.0, float("nan"), 4.0, 0.0):
        try:
            meter.set(x)
        except ValueError:
            assert meter.value == 4.0
            continue
        signal.emit(int(meter.value > 3.0))
    signal.clear()
    assert seen == [1, 1, 0]
    assert meter.value == 0.0
