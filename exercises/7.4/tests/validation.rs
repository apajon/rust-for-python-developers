use signals::*;
#[test]
fn pairs() {
    use Kind::*;
    assert_eq!(kinds(false, false), [Update]);
    assert_eq!(kinds(true, true), [Update]);
    assert_eq!(kinds(false, true), [Update, Change, Rise]);
    assert_eq!(kinds(true, false), [Update, Change, Fall]);
}
#[test]
fn initial() {
    assert_eq!(Signal::new(true).snapshot(), (true, 0, 0));
}
#[test]
fn trace() {
    use Kind::*;
    use std::{cell::RefCell, rc::Rc};
    let log = Rc::new(RefCell::new(Vec::new()));
    let out = Rc::clone(&log);
    let mut b = Bus::default();
    b.on(move |e| {
        out.borrow_mut()
            .push((e.write, e.version, e.old, e.new, e.kind))
    });
    let mut s = Signal::new(false);
    for x in [true, true, false] {
        s.set(x, &mut b);
    }
    assert_eq!(s.snapshot(), (false, 3, 2));
    assert_eq!(
        *log.borrow(),
        [
            (1, 1, false, true, Update),
            (1, 1, false, true, Change),
            (1, 1, false, true, Rise),
            (2, 1, true, true, Update),
            (3, 2, true, false, Update),
            (3, 2, true, false, Change),
            (3, 2, true, false, Fall)
        ]
    );
}
#[test]
fn silent() {
    let mut s = Signal::new(false);
    s.set(false, &mut Bus::default());
    assert_eq!(s.snapshot(), (false, 1, 0));
}
#[test]
fn failure() {
    let mut s = Signal::new(false);
    let mut b = Bus::default();
    b.on(|_| panic!("subscriber"));
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let result = catch_unwind(AssertUnwindSafe(|| s.set(true, &mut b)));
    assert!(result.is_err());
    assert_eq!(s.snapshot(), (true, 1, 1));
}

#[test]
fn filtering() {
    use std::{cell::Cell, rc::Rc};
    let counts = Rc::new(Cell::new((0, 0)));
    let mut bus = Bus::default();
    for target in [Kind::Change, Kind::Change, Kind::Rise] {
        let out = Rc::clone(&counts);
        bus.on(move |e| {
            let (calls, hits) = out.get();
            out.set((calls + 1, hits + i32::from(e.kind == target)));
        });
    }
    Signal::new(false).set(true, &mut bus);
    assert_eq!(counts.get(), (9, 3));
}
