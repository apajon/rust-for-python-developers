use lab_1_2::*;
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-10, "got {x}, expected {y}");
}

#[test]
fn scale() {
    near(metres(1250), 1.25);
    near(metres(-1), -0.001);
}

#[test]
fn limits() {
    assert!(fits_byte(0) && fits_byte(255));
    assert!(!fits_byte(-1) && !fits_byte(256) && !fits_byte(300));
}

#[test]
fn index() {
    assert_eq!([reading(0), reading(1), reading(2)], [10, 20, 30]);
}
