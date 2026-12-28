import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.2"


@pytest.mark.parametrize("x,y", [(3, 4), (0, 0), (-3, 4), (1e200, 1e200)])
def test_norm(x, y):
    import math
    assert native.norm(x, y) == pytest.approx(math.hypot(x, y))


def test_bad_type():
    with pytest.raises(TypeError):
        native.norm("3", 4)
