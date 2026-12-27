struct StateValue<T> { value:T }
impl<T> StateValue<T> {
    fn new(value:T)->Self { Self { value } }
    fn get(&self)->&T { &self.value }
    fn into_inner(self)->T { self.value }
}
fn dot<const N:usize>(a:&[f64;N],b:&[f64;N])->f64 {
    a.iter().zip(b).map(|(x,y)| x*y).sum()
}
fn main() {
    assert!(*StateValue::new(true).get());
    let s=StateValue::new(String::from("x"));
    assert_eq!(s.into_inner(),"x");
    assert_eq!(dot(&[1.,2.],&[3.,4.]),11.);
}
