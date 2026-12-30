use std::collections::HashMap;
fn main() {
    let mut readings = HashMap::<String, f64>::new();
    let key = String::from("imu");
    let old = readings.insert(key, 0.0);
    println!("{old:?} {:?}", readings.get("imu"));
    let old = readings.insert(String::from("imu"), 4.0);
    println!("{old:?} {:?}", readings.get("imu"));
    if let Some(value) = readings.get_mut("imu") {
        *value += 0.5;
    }
    println!("{:?} {:?}", readings.get("imu"), readings.get("gps"));
}
