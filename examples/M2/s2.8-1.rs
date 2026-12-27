use std::collections::HashMap;
// Reprendre Measurement et Outcome de l’énoncé
struct Registry { data: HashMap<u32,Measurement> }
impl Registry {
    fn new()->Self { Self { data:HashMap::new() } }
    fn get(&self,id:u32)->Option<&Measurement> {
        self.data.get(&id)
    }
    fn push(&mut self,m:Measurement)->Outcome {
        if !m.value.is_finite() { return Outcome::Invalid; }
        let decision=match self.data.get(&m.id) {
            Some(old) if old.timestamp_ns>=m.timestamp_ns =>
                return Outcome::Ignored,
            Some(_) => Outcome::Updated,
            None => Outcome::Inserted,
        };
        self.data.insert(m.id,m);
        decision
    }
}
