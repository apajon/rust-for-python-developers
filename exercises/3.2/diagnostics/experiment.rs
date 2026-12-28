fn main() {
    fn take(s: String) -> String {
        s
    }
    let s = String::from("x");
    let _result = take(s);
    println!("{s}");
}
