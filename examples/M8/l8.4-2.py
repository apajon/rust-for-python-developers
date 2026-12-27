from atelier_native import Meter
a = Meter(1.0)
b = a
before = a.value
print(a is b, before)
