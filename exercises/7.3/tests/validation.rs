use signals::*;
#[test]
fn empty() {
    let mut b = Bus::default();
    b.emit(&Event { version: 0 });
    assert_eq!(b.subscriber_count(), 0);
}
#[test]
fn order() {
    use std::{cell::RefCell, rc::Rc};
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut b = Bus::default();
    for name in ["A", "B"] {
        let log = Rc::clone(&log);
        b.on(move |e| log.borrow_mut().push((name, e.version)));
    }
    assert_eq!(b.subscriber_count(), 2);
    for version in [1, 2] {
        b.emit(&Event { version });
    }
    assert_eq!(*log.borrow(), [("A", 1), ("B", 1), ("A", 2), ("B", 2)]);
}
#[test]
fn private_count() {
    use std::{cell::Cell, rc::Rc};
    let seen = Rc::new(Cell::new(0));
    let mut b = Bus::default();
    {
        let prefix = String::from("axis");
        let out = Rc::clone(&seen);
        let mut n = 0;
        b.on(move |_| {
            assert_eq!(prefix, "axis");
            n += 1;
            out.set(n);
        });
    }
    assert_eq!(seen.get(), 0);
    b.emit(&Event { version: 7 });
    b.emit(&Event { version: 7 });
    assert_eq!(seen.get(), 2);
}
