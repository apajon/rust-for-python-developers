use lab_1_3::*;
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-10, "got {x}, expected {y}");
}

#[test]
fn squares() {
    near(square(-3.), 9.);
    near(square(0.5), 0.25);
}

#[test]
fn norm() {
    near(norm_2d(-3., 4.), 5.);
    near(norm_2d(0., 0.), 0.);
}

#[test]
fn distance() {
    near(distance_2d(0., 0., 3., 4.), 5.);
    near(distance_2d(1., 2., 4., 6.), 5.);
    near(distance_2d(2., 2., 2., 2.), 0.);
    near(distance_2d(-1., -1., 2., 3.), 5.);
    near(distance_2d(4., -3., 4., -5.), 2.);
}

#[test]
fn calibration() {
    near(calibrated_position(-1250, 25), -1.225);
    near(calibrated_position(32767, 18), 32.785);
    near(calibrated_position(-32768, -1), -32.769);
}
