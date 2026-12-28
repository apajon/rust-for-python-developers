#![allow(unused_variables, dead_code)]
pub mod state {
    pub struct SampleSlot<T> {
        value: T,
        version: u64,
    }
    impl<T> SampleSlot<T> {
        pub fn new(value: T) -> Self {
            todo!()
        }
        pub fn get(&self) -> &T {
            todo!()
        }
        pub fn version(&self) -> u64 {
            todo!()
        }
        pub fn set(&mut self, next: T)
        where
            T: PartialEq,
        {
            todo!()
        }
    }
}
