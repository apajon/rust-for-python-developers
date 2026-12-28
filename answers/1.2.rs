pub fn metres(mm: i32) -> f64 {
    f64::from(mm) / 1000.
}
pub fn fits_byte(n: i32) -> bool {
    u8::try_from(n).is_ok()
}
pub fn reading(i: usize) -> i32 {
    let data = [10, 20, 30];
    data[i]
}
