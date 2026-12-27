struct Event { version:u64 }
type Handler=Box<dyn FnMut(&Event)>;
struct Bus { handlers:Vec<Handler> }
