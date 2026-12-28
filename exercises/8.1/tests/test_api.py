import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.1"


def test_probe():
    assert type(native.ping()) is int
    assert native.ping() == 7


def test_arity():
    with pytest.raises(TypeError):
        native.ping(1)
