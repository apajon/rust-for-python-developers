import atelier_native as m

assert m.LESSON == "8.1", (m.LESSON, m.__file__)
from atelier_native import atelier_native as binary
import sys

print(sys.executable)
print(m.__file__)
print(binary.__file__)
print("registered", hasattr(m, "ping"))
print("result", m.ping())
