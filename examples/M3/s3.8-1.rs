struct Label { text:String }
impl Label {
    fn new(text:String)->Self { Self { text } }
    fn get(&self)->&str { &self.text }
    fn edit(&mut self)->&mut String { &mut self.text }
    fn into_inner(self)->String { self.text }
}
fn main() {
    let mut l=Label::new("x".into());
    let v=l.get();
    println!("{v}");
    l.edit().push('2');
    let name=l.into_inner();
    assert_eq!(name,"x2");
}
