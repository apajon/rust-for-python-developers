#![allow(unused_variables)]

pub const LENGTHS: [f64; 2] = [1., 0.7];
pub const MAX: [f64; 2] = [180., 150.];

pub fn deg_to_rad(a: f64) -> f64 {
    todo!()
}
pub fn rad_to_deg(a: f64) -> f64 {
    todo!()
}

pub fn prepare_joints(p: [f64; 2]) -> ([f64; 2], bool) {
    todo!()
}

pub fn forward_kinematics([a, b]: [f64; 2], [l, r]: [f64; 2]) -> (f64, f64) {
    todo!()
}

pub fn jacobian([a, b]: [f64; 2], [l, r]: [f64; 2]) -> [[f64; 2]; 2] {
    todo!()
}

pub fn dot_2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    todo!()
}

pub fn mat_vec_2d(m: [[f64; 2]; 2], v: [f64; 2]) -> [f64; 2] {
    todo!()
}

pub fn forward_velocity(q: [f64; 2], v: [f64; 2], l: [f64; 2]) -> [f64; 2] {
    todo!()
}

pub fn determinant_2d([[a, b], [c, d]]: [[f64; 2]; 2]) -> f64 {
    todo!()
}

pub fn is_singular(q: [f64; 2], l: [f64; 2]) -> bool {
    todo!()
}

pub fn configuration_status(s: bool, c: bool) -> &'static str {
    todo!()
}

pub type Row = ((f64, f64), &'static str);
pub fn analyze_trajectory(p: [[f64; 2]; 7], l: [f64; 2]) -> ([Row; 7], f64, u32, u32) {
    todo!()
}
