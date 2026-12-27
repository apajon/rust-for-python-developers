#[derive(Clone)]
struct Axis { name:String, angle:f64 }
fn main() {
    let a=Axis { name:"x".into(), angle:1. };
    let mut b=a.clone();
    b.name.push('2');
    assert_eq!(a.name,"x");
    assert_eq!(b.name,"x2");
}
