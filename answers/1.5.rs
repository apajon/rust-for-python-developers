pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
pub fn polar((x, y): (f64, f64)) -> (f64, f64) {
    (x.hypot(y), y.atan2(x))
}
pub fn dot_3d(a: [f64; 3], b: [f64; 3]) -> f64 {
    let mut s = 0.0;
    for i in 0..a.len() {
        s += a[i] * b[i];
    }
    s
}
pub fn clamp_joints(p: [f64; 6], lo: [f64; 6], hi: [f64; 6]) -> [f64; 6] {
    let mut out = [0.0; 6];
    for i in 0..p.len() {
        out[i] = clamp(p[i], lo[i], hi[i]);
    }
    out
}
pub fn mat_vec_3d(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for i in 0..out.len() {
        out[i] = dot_3d(m[i], v);
    }
    out
}
pub fn normalize(v: [f64; 2]) -> [f64; 2] {
    let r = v[0].hypot(v[1]);
    if r == 0. {
        [0.; 2]
    } else {
        [v[0] / r, v[1] / r]
    }
}
