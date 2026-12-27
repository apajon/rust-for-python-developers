struct Monitor<S> { source:S, count:u64 }
impl<S:Source> Monitor<S> {
    fn sample(&mut self)->S::Item {
        self.count=self.count.checked_add(1).expect("compteur plein");
        self.source.read()
    }
}
fn active<S:Source<Item=bool>>(s:&S)->bool { s.read() }
fn main() {
    let mut m=Monitor { source:Fixed(true), count:0 };
    assert!(m.sample());
    assert_eq!(m.count,1);
    assert!(active(&m.source));
}
