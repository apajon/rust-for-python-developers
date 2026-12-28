use lab_4_3::*;
#[test]
fn gate() {
    assert!(active(&Fixed(true)));
    assert!(!active(&Fixed(false)));
}
#[test]
fn counts() {
    let mut a = Monitor::new(Fixed(true));
    let b = Monitor::new(Fixed(false));
    assert_eq!(a.count(), 0);
    assert!(a.sample());
    assert!(a.sample());
    assert_eq!((a.count(), b.count()), (2, 0));
}
#[test]
fn opaque() {
    struct Token(u32);
    struct Seq(std::cell::Cell<u32>);
    impl Source for Seq {
        type Item = Token;
        fn read(&self) -> Token {
            let x = self.0.get();
            self.0.set(x + 1);
            Token(x)
        }
    }
    let mut m = Monitor::new(Seq(std::cell::Cell::new(7)));
    assert_eq!(m.sample().0, 7);
    assert_eq!(m.sample().0, 8);
    assert_eq!(m.count(), 2);
}
