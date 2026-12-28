use lab_5_2::*;
#[test]
fn syntax() {
    for raw in ["", "-1", "1.0"] {
        assert_eq!(index(raw), Err("index"));
    }
    assert_eq!(index(" +2 "), Ok(2));
}
#[test]
fn order() {
    assert_eq!(read_at(&[], "?"), Err("index"));
    assert_eq!(read_at(&[], "0"), Err("bounds"));
    assert_eq!(read_at(&[2., f64::NAN], "9"), Err("bounds"));
}
#[test]
fn values() {
    let xs = [2., f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -2.];
    assert_eq!(read_at(&xs, "0"), Ok(2.));
    for k in ["1", "2", "3"] {
        assert_eq!(read_at(&xs, k), Err("nonfinite"));
    }
    assert_eq!(read_at(&xs, "4"), Ok(-2.));
}
