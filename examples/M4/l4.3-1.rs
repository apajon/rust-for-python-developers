trait Source {
    type Item;
    fn read(&self)->Self::Item;
}
struct Fixed(bool);
impl Source for Fixed {
    type Item=bool;
    fn read(&self)->bool { self.0 }
}
