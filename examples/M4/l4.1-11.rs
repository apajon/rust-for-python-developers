fn observe<T>(value: &T) -> &T { value }

fn main() {
    let name = String::from("imu");
    let flag = true;
    let a = observe(&name);
    let b = observe(&flag);
    println!("{a} {b}");
    println!("{name}");
}
