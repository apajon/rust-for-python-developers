from math import isfinite

def expected(rows, sensor):
    valid = [r for r in rows
             if r[0] == sensor and isfinite(r[1])]
    return max(valid, key=lambda r: r[2], default=None)
