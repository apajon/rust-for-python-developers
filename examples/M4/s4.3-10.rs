struct Text;
impl Source for Text {
    type Item = String;
    fn read(&self) -> String { String::from("A") }
}
fn main() {
    let (mut a, b) = twice(&Text);
    a.push('B');
    assert_eq!((a.as_str(), b.as_str()), ("AB", "A"));
    let flag = Flag { source: Constant(2.0), limit: 2.0 };
    assert!(!flag.read());
}
