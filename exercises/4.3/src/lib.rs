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
pub struct Monitor<S> {
    source: S,
    count: u64,
}
impl<S: Source> Monitor<S> {
    pub fn new(source: S) -> Self {
        todo!()
    }
    pub fn count(&self) -> u64 {
        todo!()
    }
    pub fn sample(&mut self) -> S::Item {
        todo!()
    }
}
pub fn active<S: Source<Item = bool>>(source: &S) -> bool {
    todo!()
}
