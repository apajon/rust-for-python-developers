fn main() {
    fn read(xs: &[u8]) -> Result<u8, ()> {
        Ok(*xs.first()?)
    }
}
