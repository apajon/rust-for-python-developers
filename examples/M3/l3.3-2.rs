#[derive(Clone, Copy)]
struct Pose { xy: [f64; 2], yaw: f64 }

let a = Pose { xy: [1.0, 2.0], yaw: 0.5 };
let mut b = a;
b.xy[0] = 9.0;
println!("{} {} {}", a.xy[0], b.xy[0], a.yaw);
