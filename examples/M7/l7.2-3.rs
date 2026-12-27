fn once<F: FnOnce() -> String>(f: F) -> String { f() }
fn repeat<F: FnMut()>(mut f: F) {
    f();
    f();
}
