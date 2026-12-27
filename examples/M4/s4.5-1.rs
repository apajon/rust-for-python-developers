mod state {
    pub struct StateValue<T> { value:T, version:u64 }
    impl<T> StateValue<T> {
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
    let mut s=state::StateValue::new(false);
    for v in [true,true,false] { s.set(v); }
    assert_eq!((*s.get(),s.version()),(false,2));
}
