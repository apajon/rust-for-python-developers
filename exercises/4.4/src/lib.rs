#![allow(unused_variables, dead_code)]
pub trait Source {
    type Item;
    fn read(&self) -> Self::Item;
}
pub struct Fixed(pub bool);
impl Source for Fixed {
    type Item = bool;
    fn read(&self) -> bool {
        self.0
    }
}
pub struct Inverted(pub bool);
impl Source for Inverted {
    type Item = bool;
    fn read(&self) -> bool {
        todo!()
    }
}
pub fn read_static<S: Source<Item = bool>>(s: &S) -> bool {
    todo!()
}
pub fn read_dyn(s: &dyn Source<Item = bool>) -> bool {
    todo!()
}
pub fn scan(inputs: &[&dyn Source<Item = bool>]) -> Vec<bool> {
    todo!()
}
