fn length(p:&[(f64,f64)]) -> f64 {
    p.windows(2).map(|w| {
        let (x,y)=w[0];
        let (a,b)=w[1];
        (a-x).hypot(b-y)
    }).sum()
}
fn correct(v:&mut [f64], offset:f64) {
    for x in v { *x += offset; }
}
fn main() {
    let p=[(0.,0.),(3.,4.)];
    assert_eq!(length(&p),length(&p.to_vec()));
    let mut a=[1.,2.,3.];
    correct(&mut a[1..],0.5);
    assert_eq!(a,[1.,2.5,3.5]);
    let mut v=vec![1,2];
    while let Some(x)=v.pop() { println!("{x}"); }
}
