fn send(mut text: String, ready: bool) -> String {
    if ready {
        text.push_str(":ok");
        return text;
    }
    text
}
fn main() {
    let frame = String::from("imu");
    let result = send(frame, false);
    println!("{result} / {frame}");
}
