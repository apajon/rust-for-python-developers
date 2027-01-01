#[cfg(test)]
mod tests {
    use super::SampleSlot;

    #[test]
    fn wraps_only_on_change() {
        let mut s = SampleSlot { value: false, version: u64::MAX };
        s.set(false);
        assert_eq!(s.version(), u64::MAX);
        s.set(true);
        assert_eq!(s.version(), 0);
        assert!(*s.get());
    }
}
