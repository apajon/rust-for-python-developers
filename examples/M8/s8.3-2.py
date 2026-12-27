import atelier_native as a
xs = [1., 2.]
assert a.scale(xs, 3.) == [3., 6.]
assert xs == [1., 2.]
assert len("é") == 1 and a.byte_count("é") == 2
