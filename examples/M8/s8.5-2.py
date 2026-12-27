import pytest
from atelier_native import Meter
m = Meter(2.)
for x in (float("nan"), float("inf")):
    with pytest.raises(ValueError):
        m.set(x)
    assert m.value == 2.
with pytest.raises(TypeError):
    m.set("axe")
