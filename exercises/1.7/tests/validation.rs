use lab_1_7::*;
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-10, "got {x}, expected {y}");
}

#[test]
fn angles() {
    near(deg_to_rad(180.), std::f64::consts::PI);
    near(rad_to_deg(std::f64::consts::PI), 180.);
}

#[test]
fn limits() {
    let ([a, b], c) = prepare_joints([200., -170.]);
    near(a, std::f64::consts::PI);
    near(b, (-150f64).to_radians());
    assert!(c);
    assert!(!prepare_joints([-180., 150.]).1);
    assert!(prepare_joints([181., 0.]).1);
}

#[test]
fn tcp() {
    let (x, y) = forward_kinematics([0., std::f64::consts::FRAC_PI_2], LENGTHS);
    near(x, 1.);
    near(y, 0.7);
    let (x, y) = forward_kinematics([1., -1.], [2., 3.]);
    near(x, 2. * 1f64.cos() + 3.);
    near(y, 2. * 1f64.sin());
}

#[test]
fn columns() {
    let q = [0.3, -0.8];
    let h = 1e-6;
    let j = jacobian(q, LENGTHS);
    for i in 0..2 {
        let mut a = q;
        let mut b = q;
        a[i] += h;
        b[i] -= h;
        let (x, y) = forward_kinematics(a, LENGTHS);
        let (u, v) = forward_kinematics(b, LENGTHS);
        assert!((j[0][i] - (x - u) / (2. * h)).abs() < 1e-8);
        assert!((j[1][i] - (y - v) / (2. * h)).abs() < 1e-8);
    }
}

#[test]
fn products() {
    near(dot_2d([1., 2.], [3., 4.]), 11.);
    assert_eq!(mat_vec_2d([[1., 2.], [3., 4.]], [1., 2.]), [5., 11.]);
}

#[test]
fn velocity() {
    let q = [0., std::f64::consts::FRAC_PI_2];
    let [x, y] = forward_velocity(q, [0., 1.], LENGTHS);
    near(x, -0.7);
    near(y, 0.);
    let [x, y] = forward_velocity([0., std::f64::consts::FRAC_PI_2], [1., 0.5], LENGTHS);
    near(x, -1.05);
    near(y, 1.);
}

#[test]
fn singular() {
    near(determinant_2d([[1., 2.], [3., 4.]]), -2.);
    assert!(is_singular([0.; 2], LENGTHS));
    assert!(!is_singular([0., -1.], LENGTHS));
    assert!(is_singular([0., 1e-7], LENGTHS));
}

#[test]
fn labels() {
    assert_eq!(configuration_status(true, true), "Singular and clamped");
    assert_eq!(configuration_status(true, false), "Singular");
    assert_eq!(configuration_status(false, true), "Clamped");
    assert_eq!(configuration_status(false, false), "Normal");
}

#[test]
fn report() {
    let (rows, d, s, c) = analyze_trajectory(
        [
            [0., 0.],
            [0., 30.],
            [15., 45.],
            [30., 60.],
            [45., 90.],
            [90., 0.],
            [200., -170.],
        ],
        LENGTHS,
    );
    assert!((d - 4.1158).abs() < 0.00005);
    assert_eq!((s, c), (2, 1));
    assert_eq!(rows[6].1, "Clamped");
    near(rows[0].0.0, 1.7);
    let (_, d, s, c) = analyze_trajectory([[200., 0.]; 7], LENGTHS);
    near(d, 0.);
    assert_eq!((s, c), (7, 7));
}
