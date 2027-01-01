import atelier_native as m

assert m.LESSON == "8.8", (m.LESSON, m.__file__)
from importlib.metadata import version

print(version("atelier-native"))
signal = m.Signal()
meter = m.Meter(0.0)
log = []
signal.on(log.append)
for sample in (4.0, float("nan"), 4.0, 0.0):
    try:
        meter.set(sample)
    except ValueError:
        continue
    signal.emit(int(meter.value > 3.0))
signal.clear()
print(meter.value, log)
assert m.norm(3, 4) == 5
