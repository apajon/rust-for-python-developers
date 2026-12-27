use lab_1_1::*;
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-10, "got {x}, expected {y}");
}

#[test]
fn sensor() {
    near(correct(20., 1.5, 0.5), 22.5);
}

#[test]
fn signed() {
    near(correct(1., -2., -1.), -2.);
    near(correct(0., 0., 1.), -1.);
}
