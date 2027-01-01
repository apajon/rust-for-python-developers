import atelier_native as m

assert m.LESSON == "8.7", (m.LESSON, m.__file__)
import weakref

class Listener:
    def __call__(self, n):
        print("received", n)
        signal.clear()
        print("during", ref() is self)

signal = m.Signal()
listener = Listener()
ref = weakref.ref(listener)
signal.on(listener)
del listener
print("before", ref() is not None)
signal.emit(7)
print("after", ref() is not None)
signal.emit(8)
