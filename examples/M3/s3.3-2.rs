#[derive(Clone)]
struct Scan {
    id: u32,
    names: Vec<String>,
}
fn main() {
    let a = Scan { id: 7, names: vec!["imu".into()] };
    let mut b = a.clone();
    b.names[0].push('2');
    assert_eq!(a.id, b.id);
    assert_eq!(a.names[0], "imu");
    assert_eq!(b.names[0], "imu2");
    let view = &a.names[..];
    let other = view;
    assert!(std::ptr::eq(view, other));
}
