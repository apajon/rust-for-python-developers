struct Probe(&'static str);
impl Drop for Probe {
    fn drop(&mut self) {
        println!("fin {}", self.0);
    }
}
fn main() {
    let a = Probe("A");
    {
        let _b = Probe("B");
        let c = a;
        println!("dans le bloc");
        drop(c);
        println!("après drop");
    }
    println!("sortie");
}
