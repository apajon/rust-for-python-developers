pub mod state {
    pub struct SampleSlot<T> {
        value: T,
        version: u64,
    }
    impl<T> SampleSlot<T> {
        pub fn new(value: T) -> Self {
            Self { value, version: 0 }
        }
        pub fn get(&self) -> &T {
            &self.value
        }
        pub fn version(&self) -> u64 {
            self.version
        }
        pub fn set(&mut self, next: T)
        where
            T: PartialEq,
        {
            if self.value != next {
                self.value = next;
                self.version = self.version.wrapping_add(1);
            }
        }
    }
}
