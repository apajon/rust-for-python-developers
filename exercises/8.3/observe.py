import atelier_native as m

assert m.LESSON == "8.3", (m.LESSON, m.__file__)
xs = [1.0, 2.0]
ys = m.scale(xs, -2.0)
print(xs, ys, xs is ys)
for text in ("Aé", "e\u0301", "🤖"):
    print(len(text), m.byte_count(text))
