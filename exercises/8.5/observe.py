import atelier_native as m

assert m.LESSON == "8.5", (m.LESSON, m.__file__)
meter = m.Meter(2.0)
for x in ("4", float("nan"), -4.0):
    try:
        meter.set(x)
    except (TypeError, ValueError) as exc:
        print(type(exc).__name__, meter.value)
    else:
        print("accepted", meter.value)
