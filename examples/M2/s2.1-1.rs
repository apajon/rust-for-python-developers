#[derive(Debug)]
struct TrajectoryReport {
    distance_m: f64,
    singular_count: u32,
    clamped_count: u32,
}
// At the end of analyze_trajectory
// TrajectoryReport {
//     distance_m: total_distance,
//     singular_count,
//     clamped_count: saturated_count,
// }
