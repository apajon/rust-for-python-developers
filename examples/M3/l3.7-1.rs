struct Trace(&'static str);
impl Drop for Trace {
    fn drop(&mut self) { println!("fin {}",self.0); }
}
