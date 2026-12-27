#![allow(unused_variables, dead_code)]
#[derive(Debug)]
pub struct TrajectoryReport {
    pub distance_m: f64,
    pub singular_count: u32,
    pub clamped_count: u32,
}
pub fn report(summary: (f64, u32, u32)) -> TrajectoryReport {
    todo!()
}
pub fn needs_review(r: &TrajectoryReport) -> bool {
    todo!()
}
