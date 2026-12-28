pub struct Label {
    text: String,
}
impl Label {
    pub fn new(text: String) -> Self {
        Self { text }
    }
    pub fn get(&self) -> &str {
        &self.text
    }
    pub fn edit(&mut self) -> &mut String {
        &mut self.text
    }
    pub fn append(&mut self, suffix: &str) {
        self.text.push_str(suffix);
    }
    pub fn replace(&mut self, next: String) -> String {
        std::mem::replace(&mut self.text, next)
    }
    pub fn into_inner(self) -> String {
        self.text
    }
}
