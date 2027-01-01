use std::mem;

struct Slot { text: String }

impl Slot {
    fn rotate(&mut self, next: String) -> String {
        mem::replace(&mut self.text, next)
    }
}

fn main() {
    let mut slot = Slot { text: String::from("imu") };
    let next = String::from("gps");
    let old_ptr = slot.text.as_ptr();
    let new_ptr = next.as_ptr();
    let mut old = slot.rotate(next);
    assert_eq!(old.as_ptr(), old_ptr);
    assert_eq!(slot.text.as_ptr(), new_ptr);
    old.push_str("/archive");
    assert_eq!(slot.text, "gps");
    println!("{old} {}", slot.text);
}
