fn main() {
    {
        let _a = Trace("a");
        let b = Trace("b");
        let c = b;
        drop(c);
        println!("marqueur");
    }
    println!("sortie");
}
