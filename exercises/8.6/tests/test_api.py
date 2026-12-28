import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.6"


@pytest.mark.parametrize("xs", [[], [-3, 4], [0.25, -0.5], [1] * 4096])
def test_same_result(xs):
    expected = sum(x*x for x in xs)
    assert native.energy_attached(xs) == pytest.approx(expected)
    assert native.energy(xs) == pytest.approx(expected)
