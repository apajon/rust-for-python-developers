import pytest
from atelier_native import Meter

def test_rejected_update():
    meter = Meter(2.0)
    with pytest.raises(ValueError):
        meter.set(float("inf"))
    assert meter.value == 2.0
