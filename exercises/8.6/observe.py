import atelier_native as m

assert m.LESSON == "8.6", (m.LESSON, m.__file__)
class Reading:
    def __float__(self):
        print("extract")
        return -3.0

for f in (m.energy_attached, m.energy):
    print(f.__name__)
    print(f([Reading(), 4.0]))
