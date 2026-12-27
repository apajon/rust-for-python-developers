fn enqueue(queue: &mut Vec<String>, msg: String) {
    queue.push(msg);
}
fn main() {
    let mut queue = Vec::new();
    let packet = String::from("angle=12");
    enqueue(&mut queue, packet);
    println!("envoyé {packet}"); // E0382 attendu
}
