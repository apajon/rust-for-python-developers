use lab_1_6::*;

#[test]
fn codes() {
    for (i, s) in [
        (0, "Stop"),
        (1, "Start"),
        (2, "Reset"),
        (3, "Configuration"),
        (4, "Configuration"),
        (9, "Unknown"),
        (10, "Motion"),
        (19, "Motion"),
        (20, "Unknown"),
        (255, "Unknown"),
    ] {
        assert_eq!(command(i), s);
    }
}

#[test]
fn priority() {
    for e in [false, true] {
        for m in [false, true] {
            assert_eq!(state((e, true, m)), "Fault");
        }
    }
    assert_eq!(state((false, false, true)), "Inconsistent");
    assert_eq!(state((false, false, false)), "Disabled");
    assert_eq!(state((true, false, false)), "Ready");
    assert_eq!(state((true, false, true)), "Moving");
}

#[test]
fn plane() {
    for (p, s) in [
        ((0, 0), "Origin"),
        ((1, 0), "X"),
        ((0, 2), "Y"),
        ((1, 1), "I"),
        ((-1, 1), "II"),
        ((-1, -1), "III"),
        ((1, -1), "IV"),
    ] {
        assert_eq!(quadrant(p), s);
    }
}

#[test]
fn space() {
    for (v, s) in [
        ([0, 0, 0], "Null"),
        ([1, 0, 0], "X"),
        ([0, 1, 0], "Y"),
        ([0, 0, 1], "Z"),
        ([1, 1, 0], "XY"),
        ([1, 0, 1], "XZ"),
        ([0, 1, 1], "YZ"),
        ([1, 1, 1], "General"),
    ] {
        assert_eq!(vector(v), s);
    }
}
