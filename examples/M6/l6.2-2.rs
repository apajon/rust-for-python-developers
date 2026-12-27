fn close(a: f64, b: f64, abs: f64, rel: f64) -> bool {
    a.is_finite() && b.is_finite()
        && (a-b).abs() <= abs + rel * a.abs().max(b.abs())
}
#[test]
fn right_angle() {
    let x = std::f64::consts::FRAC_PI_2.cos();
    assert!(close(x, 0.0, 1e-12, 1e-9), "x = {x}");
}
