import timeit
import statistics
from atelier_native import attached, energy
for n in (8, 100_000):
    xs = [0.5] * n
    assert attached(xs) == energy(xs)
    for fn in (attached, energy):
        t = timeit.repeat(lambda: fn(xs), number=20, repeat=7)
        print(n, fn.__name__, statistics.median(t) / 20)
