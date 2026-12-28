use lab_1_5::*;
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-10, "got {x}, expected {y}");
}

#[test]
fn angle() {
    let (r, t) = polar((-1., 1.));
    near(r, 2f64.sqrt());
    near(t, 3. * std::f64::consts::PI / 4.);
}

#[test]
fn unit() {
    assert_eq!(normalize([0.; 2]), [0.; 2]);
    let [x, y] = normalize([3., 4.]);
    near(x, 0.6);
    near(y, 0.8);
}

#[test]
fn dot() {
    near(dot_3d([1., 2., 3.], [4., -5., 6.]), 12.);
}

#[test]
fn joints() {
    assert_eq!(
        clamp_joints(
            [-3., 4., 2., 0., 5., -1.],
            [-1.; 6],
            [1., 2., 3., 4., 5., 6.]
        ),
        [-1., 2., 2., 0., 5., -1.]
    );
}

#[test]
fn rows() {
    assert_eq!(
        mat_vec_3d([[1., 2., 0.], [0., 1., 3.], [2., 0., 1.]], [1., 2., 3.]),
        [5., 11., 5.]
    );
}
