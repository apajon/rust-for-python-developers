from atelier_native import total
for xs in ([1.0, 2.0], [1.0, object()], []):
    try:
        print(total(xs))
    except TypeError as exc:
        print(type(exc).__name__, exc)
