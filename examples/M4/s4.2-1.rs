impl<T> SampleSlot<T> {
    fn set_if_changed(&mut self, next:T)->bool
    where T:PartialEq {
        if self.value==next { return false; }
        self.value=next;
        true
    }
}
struct Token;
fn check() {
    let mut s=SampleSlot::new(String::from("x"));
    assert!(!s.set_if_changed(String::from("x")));
    let mut n=SampleSlot::new(f64::NAN);
    assert!(n.set_if_changed(f64::NAN));
    let t=SampleSlot::new(Token);
    let _view=t.get();
}
