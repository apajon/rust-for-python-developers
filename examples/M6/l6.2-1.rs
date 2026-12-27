// Dans src/lib.rs
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty() { assert!(Data::new().is_empty()); }
}
