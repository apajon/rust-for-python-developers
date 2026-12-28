import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.4"


def test_alias():
    a = native.Meter(1)
    b = a
    assert b.set(3) is None
    assert a.value == 3
    c = native.Meter(a.value)
    c.reset()
    assert (a.value, c.value) == (3, 0)


def test_read_only():
    a = native.Meter(1)
    with pytest.raises(AttributeError):
        a.value = 4
    assert a.value == 1
