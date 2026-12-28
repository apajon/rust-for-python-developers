#![allow(unused_variables, dead_code)]
use std::cell::Cell;
struct Guard<'a>(&'a Cell<u32>);
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}
pub fn checkpoints(early: bool) -> [u32; 3] {
    todo!()
}
pub fn finish(counter: &Cell<u32>, cancel: bool) -> bool {
    todo!()
}
