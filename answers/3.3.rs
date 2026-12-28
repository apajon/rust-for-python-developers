#[derive(Clone, Copy)]
pub struct Pose {
    pub id: u32,
    pub xy: [f64; 2],
}
#[derive(Clone)]
pub struct Sensor {
    pub id: u32,
    pub name: String,
}
pub fn shift(mut pose: Pose, dx: f64) -> Pose {
    pose.xy[0] += dx;
    pose
}
pub fn renamed(source: &Sensor, suffix: &str) -> Sensor {
    let mut next = source.clone();
    next.name.push_str(suffix);
    next
}
pub fn handoff(sensor: Sensor) -> Sensor {
    sensor
}
