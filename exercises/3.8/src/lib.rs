#![allow(unused_variables, dead_code)]
pub struct Label {
    text: String,
}
impl Label {
    pub fn new(text: String) -> Self {
        todo!()
    }
    pub fn get(&self) -> &str {
        todo!()
    }
    pub fn edit(&mut self) -> &mut String {
        todo!()
    }
    pub fn append(&mut self, suffix: &str) {
        todo!()
    }
    pub fn replace(&mut self, next: String) -> String {
        todo!()
    }
    pub fn into_inner(self) -> String {
        todo!()
    }
}
