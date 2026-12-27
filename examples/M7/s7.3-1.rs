impl Bus {
    fn on<F:FnMut(&Event)+'static>(&mut self,f:F) {
        self.handlers.push(Box::new(f));
    }
    fn emit(&mut self,e:&Event) {
        for f in &mut self.handlers { f(e); }
    }
}
fn main() {
    let mut bus=Bus { handlers:vec![] };
    let prefix=String::from("état");
    bus.on(move |e| println!("{prefix} {}",e.version));
    let mut n=0;
    bus.on(move |_| { n+=1; println!("{n}"); });
    bus.emit(&Event { version:1 });
    bus.emit(&Event { version:2 });
}
