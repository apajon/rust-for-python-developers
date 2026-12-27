pub struct Registry { data:Data }
impl Registry {
    pub fn new()->Self { Self { data:Data::new() } }
    pub fn get(&self,k:u32)->Option<f64> {
        self.data.get(&k).copied()
    }
}
impl Default for Registry {
    fn default()->Self { Self::new() }
}
