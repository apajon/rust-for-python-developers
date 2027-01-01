use std::collections::HashMap;
fn main() {
    let readings = HashMap::from([("axis", 0.0), ("imu", f64::NAN)]);
    for key in ["axis", "gps", "imu"] {
        let found = readings.get(key).copied();
        println!("{key} {found:?} {}", found.unwrap_or(0.0));
    }
}
