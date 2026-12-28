#![allow(unused_variables, dead_code)]
pub struct SampleSlot<T> {
    value: T,
}
impl<T> SampleSlot<T> {
    pub fn new(value: T) -> Self {
        todo!()
    }
    pub fn get(&self) -> &T {
        todo!()
    }
    pub fn set_if_changed(&mut self, next: T) -> bool
    where
        T: PartialEq,
    {
        todo!()
    }
}
