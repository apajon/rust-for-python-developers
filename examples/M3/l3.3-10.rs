#[derive(Clone)]
struct Reading {
    id: u32,
    data: [f64; 2],
}

fn main() {
    let a = Reading { id: 12, data: [3.0, 4.0] };
    let mut b = a;
    b.data[0] = 0.0;
    println!("{} {:?} {:?}", a.id, a.data, b.data);
}
