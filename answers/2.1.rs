#[derive(Debug)]
pub struct TrajectoryReport {
    pub distance_m: f64,
    pub singular_count: u32,
    pub clamped_count: u32,
}
pub fn report(summary: (f64, u32, u32)) -> TrajectoryReport {
    let (distance_m, singular_count, clamped_count) = summary;
    TrajectoryReport {
        distance_m,
        singular_count,
        clamped_count,
    }
}
pub fn needs_review(r: &TrajectoryReport) -> bool {
    r.singular_count > 0 || r.clamped_count > 0
}
