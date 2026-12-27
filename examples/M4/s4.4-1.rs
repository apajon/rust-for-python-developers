struct Inverted(bool);
impl Source for Inverted {
    type Item=bool;
    fn read(&self)->bool { !self.0 }
}
fn main() {
    let a=Fixed(true);
    let b=Inverted(true);
    let inputs:[&dyn Source<Item=bool>;2]=[&a,&b];
    assert!(read_dyn(inputs[0]));
    assert!(!read_dyn(inputs[1]));
    assert!(read_static(&a));
}
