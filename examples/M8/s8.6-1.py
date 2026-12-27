from timeit import repeat
import atelier_native as a
for n in (3, 100_000):
    xs = [1.0] * n
    for f in (a.energy, a.energy_attached):
        assert f(xs) == n
        print(n, f.__name__, min(repeat(
            lambda: f(xs), number=20, repeat=5)))
