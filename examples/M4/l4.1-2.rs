struct Frame<T, const N: usize> {
    samples: [T; N],
}
impl<T, const N: usize> Frame<T, N> {
    fn first(&self) -> Option<&T> {
        self.samples.first()
    }
}
