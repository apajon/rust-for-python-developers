struct Lease(&'static str);
impl Drop for Lease {
    fn drop(&mut self) { println!("end {}", self.0); }
}

fn main() {
    let a = Lease("A");
    let _ = Lease("B");
    let _c = Lease("C");
    let _ = a;
    println!("work");
}
