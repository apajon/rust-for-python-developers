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
    let mut v = vec![Kind::Update];
    if old != new {
        v.push(Kind::Change);
        v.push(if new { Kind::Rise } else { Kind::Fall });
    }
    v
}
pub struct Signal {
    value: bool,
    write: u64,
    version: u64,
}
impl Signal {
    pub fn new(value: bool) -> Self {
        Self {
            value,
            write: 0,
            version: 0,
        }
    }
    pub fn snapshot(&self) -> (bool, u64, u64) {
        (self.value, self.write, self.version)
    }
    pub fn set(&mut self, new: bool, bus: &mut Bus) {
        let old = self.value;
        let write = self.write.checked_add(1).expect("write overflow");
        let version = self
            .version
            .checked_add(u64::from(old != new))
            .expect("version overflow");
        self.value = new;
        self.write = write;
        self.version = version;
        for kind in kinds(old, new) {
            bus.emit(&Event {
                old,
                new,
                kind,
                write,
                version,
            });
        }
    }
}
