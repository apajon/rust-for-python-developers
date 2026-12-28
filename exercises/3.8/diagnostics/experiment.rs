fn main() {
    let mut s = String::from("arm");
    let view = s.as_str();
    s.push_str("/1");
    println!("{view}");
}
