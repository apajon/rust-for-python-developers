use crate::Bus;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Update,
    Change,
    Rise,
    Fall,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub old: bool,
    pub new: bool,
    pub kind: Kind,
    pub write: u64,
    pub version: u64,
}
pub fn kinds(old: bool, new: bool) -> Vec<Kind> {
    todo!()
}
pub struct Signal {
    value: bool,
    write: u64,
    version: u64,
}
impl Signal {
    pub fn new(value: bool) -> Self {
        todo!()
    }
    pub fn snapshot(&self) -> (bool, u64, u64) {
        todo!()
    }
    pub fn set(&mut self, new: bool, bus: &mut Bus) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn write_limit_preserves_state() {
        let mut signal = Signal {
            value: false,
            write: u64::MAX,
            version: 8,
        };
        let before = signal.snapshot();
        let mut bus = Bus::default();
        let result = catch_unwind(AssertUnwindSafe(|| signal.set(true, &mut bus)));
        assert!(result.is_err());
        assert_eq!(signal.snapshot(), before);
    }
}
