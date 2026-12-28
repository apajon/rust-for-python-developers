import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.5"


@pytest.mark.parametrize("x", [float("nan"), float("inf"), -float("inf")])
def test_nonfinite(x):
    with pytest.raises(ValueError, match="nonfinite value"):
        native.Meter(x)
    a = native.Meter(3)
    with pytest.raises(ValueError, match="nonfinite value"):
        a.set(x)
    assert a.value == 3


def test_conversion():
    a = native.Meter(2)
    with pytest.raises(TypeError):
        a.set("4")
    assert a.value == 2
    a.set(-4)
    assert a.value == -4
