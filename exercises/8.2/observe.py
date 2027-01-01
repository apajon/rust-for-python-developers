import atelier_native as m

assert m.LESSON == "8.2", (m.LESSON, m.__file__)
print(m.norm(3, 4))
try:
    m.norm("3", 4)
except TypeError:
    print("TypeError")
else:
    raise AssertionError("unexpected conversion")
