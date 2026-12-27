use std::collections::HashMap;
pub struct Measurement {
    pub id: u32,
    pub value: f64,
    pub timestamp_ns: u64,
}
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Inserted,
    Updated,
    Ignored,
    Invalid,
}
pub struct Registry {
    data: HashMap<u32, Measurement>,
}
impl Registry {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }
    pub fn get(&self, id: u32) -> Option<&Measurement> {
        self.data.get(&id)
    }
    pub fn push(&mut self, m: Measurement) -> Outcome {
        if !m.value.is_finite() {
            return Outcome::Invalid;
        }
        let outcome = match self.get(m.id) {
            None => Outcome::Inserted,
            Some(old) if old.timestamp_ns >= m.timestamp_ns => return Outcome::Ignored,
            Some(_) => Outcome::Updated,
        };
        self.data.insert(m.id, m);
        outcome
    }
    pub fn ingest(&mut self, batch: Vec<Measurement>) -> Vec<Outcome> {
        let mut out = Vec::new();
        for m in batch {
            out.push(self.push(m));
        }
        out
    }
}
