struct Constant<T>(T);
impl<T: Copy> Source for Constant<T> {
    type Item = T;
    fn read(&self) -> T { self.0 }
}

fn twice<S: Source>(s: &S) -> (S::Item, S::Item) {
    (s.read(), s.read())
}
