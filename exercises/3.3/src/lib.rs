#![allow(unused_variables, dead_code)]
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
    todo!()
}
pub fn renamed(source: &Sensor, suffix: &str) -> Sensor {
    todo!()
}
pub fn handoff(sensor: Sensor) -> Sensor {
    todo!()
}
