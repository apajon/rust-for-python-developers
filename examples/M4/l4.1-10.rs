struct Label { value: String }
struct Enabled { value: bool }

impl Label {
    fn get(&self) -> &String { &self.value }
}
impl Enabled {
    fn get(&self) -> &bool { &self.value }
}

fn main() {
    let label = Label { value: String::from("arm") };
    let enabled = Enabled { value: true };
    println!("{} {}", label.get(), enabled.get());
}
