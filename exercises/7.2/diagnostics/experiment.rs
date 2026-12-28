fn main() {
    let s = String::from("x");
    let f = move || s;
    let _a = f();
    let _b = f();
}
