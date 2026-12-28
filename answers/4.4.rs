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
        !self.0
    }
}
pub fn read_static<S: Source<Item = bool>>(s: &S) -> bool {
    s.read()
}
pub fn read_dyn(s: &dyn Source<Item = bool>) -> bool {
    s.read()
}
pub fn scan(inputs: &[&dyn Source<Item = bool>]) -> Vec<bool> {
    inputs.iter().map(|s| read_dyn(*s)).collect()
}
