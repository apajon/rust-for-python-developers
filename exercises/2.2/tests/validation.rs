use lab_2_2::*;
#[test]
fn identity() {
    let m = Measurement::new(12, 20., 5);
    assert_eq!((m.id, m.timestamp_ns), (12, 5));
}
#[test]
fn read() {
    let m = Measurement::new(3, -2., 0);
    assert_eq!(m.get(), -2.);
    assert_eq!(m.get(), -2.);
}
#[test]
fn update() {
    let mut m = Measurement::new(12, 20., 5);
    m.update(21., 6);
    assert_eq!((m.id, m.get(), m.timestamp_ns), (12, 21., 6));
    m.update(21., 7);
    assert_eq!(m.timestamp_ns, 7);
}
