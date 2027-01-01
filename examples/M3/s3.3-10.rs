#[derive(Clone, Copy)]
struct Reading {
    id: u32,
    data: [f64; 2],
}

fn main() {
    let a = Reading { id: 12, data: [3.0, 4.0] };
    let mut b = a;
    b.data[0] = 0.0;
    assert_eq!(a.data, [3.0, 4.0]);
    assert_eq!(b.data, [0.0, 4.0]);
    let mut tags = vec![String::from("imu")];
    let old = tags.clone();
    tags[0].push_str("/raw");
    assert_eq!(old[0], "imu");
    println!("{} {:?} {:?}", a.id, old, tags);
}
