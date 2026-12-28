use crate::Event;
type Handler = Box<dyn FnMut(&Event)>;
#[derive(Default)]
pub struct Bus {
    handlers: Vec<Handler>,
}
impl Bus {
    pub fn on<F: FnMut(&Event) + 'static>(&mut self, f: F) {
        self.handlers.push(Box::new(f));
    }
    pub fn emit(&mut self, e: &Event) {
        for handler in &mut self.handlers {
            handler(e);
        }
    }
    pub fn subscriber_count(&self) -> usize {
        self.handlers.len()
    }
}
