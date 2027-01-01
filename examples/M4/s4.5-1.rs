mod state {
    pub struct SampleSlot<T> { value:T, version:u64 }
    impl<T> SampleSlot<T> {
        pub fn new(value:T)->Self { Self { value,version:0 } }
        pub fn get(&self)->&T { &self.value }
        pub fn version(&self)->u64 { self.version }
        pub fn set(&mut self,next:T) where T:PartialEq {
            if self.value!=next {
                self.value=next;
                self.version=self.version.wrapping_add(1);
            }
        }
    }
}
fn main() {
    let mut s=state::SampleSlot::new(false);
    assert_eq!(s.version(), 0);
    for (value, expected) in [(true, 1), (true, 1), (false, 2)] {
        s.set(value);
        assert_eq!((*s.get(), s.version()), (value, expected));
    }
}
