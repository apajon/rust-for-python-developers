use std::cell::Cell;

fn main() {
    let slot = state::SampleSlot::new(Cell::new(false));
    let before = slot.version();
    slot.get().set(true);
    assert!(slot.get().get());
    assert_eq!(slot.version(), before);
}
