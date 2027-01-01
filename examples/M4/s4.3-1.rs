struct Monitor<S> {
    source: S,
    count: u64,
}
impl<S: Source> Monitor<S> {
    fn new(source: S) -> Self { Self { source, count: 0 } }
    fn count(&self) -> u64 { self.count }
    fn sample(&mut self) -> S::Item {
        self.count = self.count.checked_add(1).expect("counter full");
        self.source.read()
    }
}
fn active<S: Source<Item = bool>>(s: &S) -> bool { s.read() }

fn main() {
    let mut switch = Monitor::new(Fixed(true));
    let mut level = Monitor::new(Constant(2.5_f64));
    assert_eq!((switch.count(), level.count()), (0, 0));
    assert!(switch.sample());
    assert!(switch.sample());
    assert_eq!((switch.count(), level.count()), (2, 0));
    assert_eq!(level.sample(), 2.5);
    assert_eq!((switch.count(), level.count()), (2, 1));
    assert!(active(&switch.source));
}
