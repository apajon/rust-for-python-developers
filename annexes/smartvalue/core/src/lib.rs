#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub old_value: bool,
    pub new_value: bool,
    pub version: u64,
    pub timestamp_ns: u128,
}

#[derive(Debug, PartialEq)]
pub struct Exhausted;

pub struct State {
    value: bool,
    version: u64,
    timestamp_ns: u128,
}

impl State {
    pub fn new(value: bool) -> Self {
        Self { value, version: 0, timestamp_ns: 0 }
    }
    pub fn get(&self) -> bool { self.value }
    pub fn version(&self) -> u64 { self.version }
    pub fn timestamp_ns(&self) -> u128 { self.timestamp_ns }

    pub fn set(&mut self, next: bool, t: u128)
        -> Result<Change, Exhausted> {
        let old = self.value;
        if old != next {
            self.version = self.version.checked_add(1)
                .ok_or(Exhausted)?;
        }
        self.value = next;
        self.timestamp_ns = t;
        Ok(Change {
            old_value: old, new_value: next,
            version: self.version, timestamp_ns: t,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_time_and_repeat() {
        let mut s = State::new(false);
        for (next,t,v) in [(true,5,1),(true,6,1),(false,6,2)] {
            let e = s.set(next,t).unwrap();
            assert_eq!((s.get(),e.version,e.timestamp_ns),(next,v,t));
        }
    }

    #[test]
    fn overflow_preserves_state() {
        let mut s = State::new(false);
        s.version = u64::MAX;
        assert!(s.set(true,1).is_err());
        assert!(!s.get());
        assert_eq!(s.timestamp_ns(),0);
        assert!(s.set(false,2).is_ok());
    }
}
