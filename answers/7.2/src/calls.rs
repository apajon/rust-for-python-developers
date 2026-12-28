pub fn twice<F: FnMut()>(mut f: F) {
    f();
    f();
}
pub fn once<F: FnOnce() -> String>(f: F) -> String {
    f()
}
pub fn collect_steps<F: FnMut() -> i32>(n: usize, mut next: F) -> Vec<i32> {
    (0..n).map(|_| next()).collect()
}
