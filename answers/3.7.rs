use std::cell::Cell;
struct Guard<'a>(&'a Cell<u32>);
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}
pub fn checkpoints(early: bool) -> [u32; 3] {
    let count = Cell::new(0);
    let inside;
    let after;
    {
        let _a = Guard(&count);
        {
            let b = Guard(&count);
            let c = b;
            if early {
                drop(c);
            }
            inside = count.get();
        }
        after = count.get();
    }
    [inside, after, count.get()]
}
pub fn finish(counter: &Cell<u32>, cancel: bool) -> bool {
    let _guard = Guard(counter);
    if cancel {
        return false;
    }
    true
}
