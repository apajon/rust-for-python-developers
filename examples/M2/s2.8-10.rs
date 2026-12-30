use lab_2_8::{Measurement, Outcome, Registry};

#[test]
fn invalid_future_does_not_block_a_valid_sample() {
    let mut r = Registry::new();
    for (t, value, expected) in [
        (100, 2.0, Outcome::Inserted),
        (200, f64::NAN, Outcome::Invalid),
        (101, 3.0, Outcome::Updated),
    ] {
        let m = Measurement { id: 12, value, timestamp_ns: t };
        assert_eq!(r.push(m), expected);
    }
    let Some(last) = r.get(12) else { panic!("missing sample") };
    assert_eq!((last.timestamp_ns, last.value), (101, 3.0));
}
