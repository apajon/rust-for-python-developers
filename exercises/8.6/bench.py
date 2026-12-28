import statistics
import timeit
import atelier_native as m

assert m.LESSON == "8.6"
for size, calls in [(8, 10000), (100000, 20)]:
    xs = [float(i % 11) for i in range(size)]
    expected = sum(x*x for x in xs)
    for fn in (m.energy_attached, m.energy):
        assert fn(xs) == expected
        samples = timeit.repeat(lambda: fn(xs), number=calls, repeat=5)
        print(size, fn.__name__, statistics.median(samples) * 1e6 / calls, "us/call")
