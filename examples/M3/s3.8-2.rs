struct Label { text: String }
impl Label {
    fn new(text: String) -> Self { Self { text } }
    fn get(&self) -> &str { &self.text }
    fn append(&mut self, suffix: &str) {
        self.text.push_str(suffix);
    }
    fn replace(&mut self, next: String) -> String {
        std::mem::replace(&mut self.text, next)
    }
    fn into_inner(self) -> String { self.text }
}
fn main() {
    let mut label = Label::new(String::from("A"));
    let before = label.get().len();
    label.append("-1");
    assert_eq!(before, 1);
    let old = label.replace(String::new());
    assert_eq!(old, "A-1");
    assert_eq!(label.get(), "");
    assert_eq!(label.replace("B".into()), "");
    assert_eq!(label.into_inner(), "B");
    assert_eq!(old, "A-1");
}
