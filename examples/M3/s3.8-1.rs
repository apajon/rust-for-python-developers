struct Label { text: String }

impl Label {
    fn new(text: String) -> Self { Self { text } }
    fn get(&self) -> &str { &self.text }
    fn edit(&mut self) -> &mut String { &mut self.text }
    fn replace(&mut self, next: String) -> String {
        std::mem::replace(&mut self.text, next)
    }
    fn into_inner(self) -> String { self.text }
}

fn main() {
    let mut label = Label::new(String::from("imu"));
    let view = label.get();
    println!("{view}");
    label.edit().push_str("/raw");
    assert_eq!(label.get(), "imu/raw");
    let old = label.replace(String::from("gps"));
    assert_eq!(old, "imu/raw");
    assert_eq!(label.into_inner(), "gps");
}
