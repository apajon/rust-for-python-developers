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
    pub fn into_inner(self) -> T {
        todo!()
    }
}
pub fn dot<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    todo!()
}
