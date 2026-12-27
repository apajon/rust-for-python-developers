use std::collections::HashMap;
let mut counts: HashMap<String, u32> = HashMap::new();
for name in ["imu", "gps", "imu"] {
    let counter = counts.entry(name.to_owned()).or_insert(0);
    *counter += 1;
}
println!("{:?}", counts.get("imu"));
println!("{:?}", counts.get("lidar"));
