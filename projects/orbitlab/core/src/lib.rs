#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub was_in_shadow: bool,
    pub in_shadow: bool,
    pub version: u64,
    pub timestamp_ns: u128,
}

#[derive(Debug, PartialEq)]
pub struct Exhausted;

pub struct Revision<T> {
    value: T,
    version: u64,
    timestamp_ns: u128,
}

impl<T> Revision<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            version: 0,
            timestamp_ns: 0,
        }
    }
    pub fn value(&self) -> &T {
        &self.value
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    pub fn timestamp_ns(&self) -> u128 {
        self.timestamp_ns
    }
}

impl<T: PartialEq> Revision<T> {
    pub fn replace(&mut self, next: T, t: u128) -> Result<T, Exhausted> {
        // BEGIN 2
        if self.value != next {
            self.version = self.version.checked_add(1).ok_or(Exhausted)?;
        }
        self.timestamp_ns = t;
        Ok(std::mem::replace(&mut self.value, next))
        // END
    }
}

pub type State = Revision<bool>;

impl Revision<bool> {
    pub fn in_shadow(&self) -> bool {
        *self.value()
    }

    pub fn observe(&mut self, next: bool, t: u128) -> Result<Change, Exhausted> {
        // BEGIN 3
        let old = self.replace(next, t)?;
        Ok(Change {
            was_in_shadow: old,
            in_shadow: next,
            version: self.version,
            timestamp_ns: t,
        })
        // END
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_time_and_repeat() {
        let mut s = State::new(false);
        for (next, t, v) in [(true, 5, 1), (true, 6, 1), (false, 6, 2)] {
            let e = s.observe(next, t).unwrap();
            assert_eq!((s.in_shadow(), e.version, e.timestamp_ns), (next, v, t));
        }
    }

    #[test]
    fn overflow_preserves_state() {
        let mut s = State::new(false);
        s.version = u64::MAX;
        assert!(s.observe(true, 1).is_err());
        assert!(!s.in_shadow());
        assert_eq!(s.timestamp_ns(), 0);
        assert!(s.observe(false, 2).is_ok());
    }

    #[test]
    fn owned_text() {
        let mut s = Revision::new(String::from("sun"));
        let old = s.replace(String::from("shade"), 8).unwrap();
        assert_eq!(old, "sun");
        assert_eq!(s.value(), "shade");
        assert_eq!(s.version(), 1);
        s.replace(String::from("shade"), 3).unwrap();
        assert_eq!((s.version(), s.timestamp_ns()), (1, 3));
    }

    #[test]
    fn previous_value_survives_reversal() {
        let mut s = State::new(false);
        let e = s.observe(true, 100).unwrap();
        let last = s.observe(false, 90).unwrap();
        assert!(!e.was_in_shadow && e.in_shadow);
        assert!(last.was_in_shadow && !last.in_shadow);
        assert_eq!((e.version, e.timestamp_ns), (1, 100));
        assert_eq!((s.version(), s.timestamp_ns()), (2, 90));
    }

    #[test]
    fn last_revision_is_usable() {
        let mut s = State::new(true);
        s.version = u64::MAX - 1;
        s.observe(false, 10).unwrap();
        assert_eq!(s.version(), u64::MAX);
        assert!(s.observe(true, 11).is_err());
        assert_eq!(
            (s.in_shadow(), s.version(), s.timestamp_ns()),
            (false, u64::MAX, 10)
        );
    }
}
