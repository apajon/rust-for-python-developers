"""End-to-end CPython calls. No performance threshold."""
from statistics import median
from timeit import repeat
from reference import EclipseTracker as Pure
from orbitlab_native import EclipseTracker as Native


def measure(factory, mode, count=20_000):
    tracker = factory(False)
    if mode == "callback":
        tracker.on_transition(lambda event: None)
    operations = {
        "read": ("v.in_shadow()", 1),
        "repeat": ("v.observe(False)", 1),
        "edge": ("v.observe(True); v.observe(False)", 2),
        "callback": ("v.observe(True); v.observe(False)", 2),
    }
    stmt, calls = operations[mode]
    try:
        samples = repeat(stmt, globals={"v": tracker}, number=count, repeat=7)
        return median(samples) * 1e9 / (count * calls)
    finally:
        tracker.clear()


if __name__ == "__main__":
    print("median ns/call | Python | native")
    for mode in ("read", "repeat", "edge", "callback"):
        print(f"{mode:14} {measure(Pure, mode):8.1f} {measure(Native, mode):8.1f}")
