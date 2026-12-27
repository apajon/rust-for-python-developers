struct Flag<S> { source: S, limit: f64 }
impl<S: Source<Item = f64>> Source for Flag<S> {
    type Item = bool;
    fn read(&self) -> bool {
        self.source.read() > self.limit
    }
}
