struct Slot { text: String }

impl Slot {
    fn rotate(&mut self, next: String) -> String {
        let old = self.text;
        self.text = next;
        old
    }
}

fn main() {
    let mut slot = Slot { text: String::from("imu") };
    let old = slot.rotate(String::from("gps"));
    println!("{old} {}", slot.text);
}
