#[derive(Clone, Copy)]
struct Axis { id:u32, angle:f64 }
let a=Axis { id:2, angle:0.4 };
let b=a;
println!("{} {}",a.id,b.angle);
