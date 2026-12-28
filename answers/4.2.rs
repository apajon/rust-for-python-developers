pub struct SampleSlot<T> {
    value: T,
}
impl<T> SampleSlot<T> {
    pub fn new(value: T) -> Self {
        Self { value }
    }
    pub fn get(&self) -> &T {
        &self.value
    }
    pub fn set_if_changed(&mut self, next: T) -> bool
    where
        T: PartialEq,
    {
        if self.value == next {
            return false;
        }
        self.value = next;
        true
    }
}
