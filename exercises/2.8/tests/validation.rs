use Outcome::*;
use lab_2_8::*;
fn m(id: u32, value: f64, timestamp_ns: u64) -> Measurement {
    Measurement {
        id,
        value,
        timestamp_ns,
    }
}
#[test]
fn empty() {
    let r = Registry::new();
    assert!(r.get(12).is_none());
}
#[test]
fn first() {
    let mut r = Registry::new();
    assert_eq!(r.push(m(12, 20., 5)), Inserted);
    let p = r.get(12).unwrap();
    assert_eq!((p.id, p.value, p.timestamp_ns), (12, 20., 5));
}
#[test]
fn order() {
    let mut r = Registry::new();
    r.push(m(12, 20., 5));
    assert_eq!(r.push(m(12, 21., 5)), Ignored);
    assert_eq!(r.push(m(12, 19., 4)), Ignored);
    assert_eq!(r.get(12).unwrap().value, 20.);
    assert_eq!(r.push(m(12, 22., 6)), Updated);
    assert_eq!(r.get(12).unwrap().timestamp_ns, 6);
}
#[test]
fn invalid() {
    let mut r = Registry::new();
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(r.push(m(1, x, 7)), Invalid);
        assert!(r.get(1).is_none());
    }
    r.push(m(1, 20., 5));
    assert_eq!(r.push(m(1, f64::NAN, 4)), Invalid);
    assert_eq!(r.push(m(1, f64::NAN, 7)), Invalid);
    assert_eq!(r.get(1).unwrap().value, 20.);
    assert_eq!(r.push(m(1, 22., 6)), Updated);
}
#[test]
fn batch() {
    let mut r = Registry::new();
    let results = r.ingest(vec![
        m(12, 20., 5),
        m(12, 21., 5),
        m(12, 22., 6),
        m(12, f64::NAN, 7),
        m(2, 1., 0),
    ]);
    assert_eq!(results, [Inserted, Ignored, Updated, Invalid, Inserted]);
    assert_eq!(r.get(12).unwrap().value, 22.);
    assert_eq!(r.get(2).unwrap().value, 1.);
    assert!(r.ingest(vec![]).is_empty());
}
