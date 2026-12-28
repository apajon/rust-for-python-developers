pub const LENGTHS: [f64; 2] = [1., 0.7];
pub const MAX: [f64; 2] = [180., 150.];

pub fn deg_to_rad(a: f64) -> f64 {
    a.to_radians()
}
pub fn rad_to_deg(a: f64) -> f64 {
    a.to_degrees()
}

pub fn prepare_joints(p: [f64; 2]) -> ([f64; 2], bool) {
    let mut q = [0.; 2];
    let mut changed = false;
    for i in 0..p.len() {
        let v = p[i].clamp(-MAX[i], MAX[i]);
        changed |= v != p[i];
        q[i] = deg_to_rad(v);
    }
    (q, changed)
}

pub fn forward_kinematics([a, b]: [f64; 2], [l, r]: [f64; 2]) -> (f64, f64) {
    let (s, c) = a.sin_cos();
    let (t, d) = (a + b).sin_cos();
    (l * c + r * d, l * s + r * t)
}

pub fn jacobian([a, b]: [f64; 2], [l, r]: [f64; 2]) -> [[f64; 2]; 2] {
    let (s, c) = a.sin_cos();
    let (t, d) = (a + b).sin_cos();
    [[-l * s - r * t, -r * t], [l * c + r * d, r * d]]
}

pub fn dot_2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn mat_vec_2d(m: [[f64; 2]; 2], v: [f64; 2]) -> [f64; 2] {
    [dot_2d(m[0], v), dot_2d(m[1], v)]
}

pub fn forward_velocity(q: [f64; 2], v: [f64; 2], l: [f64; 2]) -> [f64; 2] {
    mat_vec_2d(jacobian(q, l), v)
}

pub fn determinant_2d([[a, b], [c, d]]: [[f64; 2]; 2]) -> f64 {
    a * d - b * c
}

pub fn is_singular(q: [f64; 2], l: [f64; 2]) -> bool {
    determinant_2d(jacobian(q, l)).abs() < 1e-6
}

pub fn configuration_status(s: bool, c: bool) -> &'static str {
    match (s, c) {
        (true, true) => "Singular and clamped",
        (true, false) => "Singular",
        (false, true) => "Clamped",
        (false, false) => "Normal",
    }
}

pub type Row = ((f64, f64), &'static str);
pub fn analyze_trajectory(p: [[f64; 2]; 7], l: [f64; 2]) -> ([Row; 7], f64, u32, u32) {
    let mut rows = [((0.0, 0.0), ""); 7];
    let (mut d, mut ns, mut nc) = (0., 0, 0);
    for i in 0..p.len() {
        let (q, c) = prepare_joints(p[i]);
        let s = is_singular(q, l);
        let (x, y) = forward_kinematics(q, l);
        rows[i] = ((x, y), configuration_status(s, c));
        if s {
            ns += 1;
        }
        if c {
            nc += 1;
        }
        if i > 0 {
            let (a, b) = rows[i - 1].0;
            d += (x - a).hypot(y - b);
        }
    }
    (rows, d, ns, nc)
}
