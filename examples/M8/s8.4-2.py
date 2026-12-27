from atelier_native import Meter
a = Meter(1.0)
b = a
b.set(2.0)
assert a is b and a.value == 2.0
c = Meter(a.value)
c.set(3.0)
assert a.value == 2.0
