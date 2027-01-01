import atelier_native as m

assert m.LESSON == "8.4", (m.LESSON, m.__file__)
a = m.Meter(1.0)
b = a
before = a.value
b.set(3.0)
c = m.Meter(a.value)
c.reset()
print(a is b, a is c)
print(before, a.value, b.value, c.value)
