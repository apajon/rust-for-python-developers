fn numerical_column(q: [f64; 2], axis: usize) -> [f64; 2] {
    let h = 1e-5;
    let mut plus = q;
    let mut minus = q;
    plus[axis] += h;
    minus[axis] -= h;
    let (xp, yp) = forward_kinematics(plus, LINK_LENGTHS);
    let (xm, ym) = forward_kinematics(minus, LINK_LENGTHS);
    [(xp - xm) / (2.0*h), (yp - ym) / (2.0*h)]
}
