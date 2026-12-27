# test_api.py
import atelier_native as a
def test_smoke():
    assert a.norm(3., 4.) == 5.
    assert a.Meter(3.).value == 3.
    s = a.Signal()
    log = []
    s.on(log.append)
    s.emit(8)
    assert log == [8]
