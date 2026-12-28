pub trait Source {
    type Item;
    fn read(&self) -> Self::Item;
}
pub struct Fixed(pub bool);
impl Source for Fixed {
    type Item = bool;
    fn read(&self) -> bool {
        self.0
    }
}
pub struct Monitor<S> {
    source: S,
    count: u64,
}
impl<S: Source> Monitor<S> {
    pub fn new(source: S) -> Self {
        Self { source, count: 0 }
    }
    pub fn count(&self) -> u64 {
        self.count
    }
    pub fn sample(&mut self) -> S::Item {
        self.count = self.count.checked_add(1).expect("counter full");
        self.source.read()
    }
}
pub fn active<S: Source<Item = bool>>(source: &S) -> bool {
    source.read()
}
