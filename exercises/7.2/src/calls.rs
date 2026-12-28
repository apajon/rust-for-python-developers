pub fn twice<F: FnMut()>(mut f: F) {
    todo!()
}
pub fn once<F: FnOnce() -> String>(f: F) -> String {
    todo!()
}
pub fn collect_steps<F: FnMut() -> i32>(n: usize, mut next: F) -> Vec<i32> {
    todo!()
}
