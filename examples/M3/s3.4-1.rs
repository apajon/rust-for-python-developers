fn shift(xs:&mut [f64],d:f64) {
    for x in xs { *x+=d; }
}
fn main() {
    let mut v=vec![1,2];
    let first=&v[0];
    println!("{first}");
    v.push(3);
    let mut a=[1.,2.,3.];
    shift(&mut a[1..],0.5);
    assert_eq!(a,[1.,2.5,3.5]);
}
