use crate::Event;
type Handler = Box<dyn FnMut(&Event)>;
#[derive(Default)]
pub struct Bus {
    handlers: Vec<Handler>,
}
impl Bus {
    pub fn on<F: FnMut(&Event) + 'static>(&mut self, f: F) {
        todo!()
    }
    pub fn emit(&mut self, e: &Event) {
        todo!()
    }
    pub fn subscriber_count(&self) -> usize {
        todo!()
    }
}
