enum Alarm {
    Clear,
    Triggered(u16),
}
fn main() {
    let alarm = Alarm::Triggered(0);
    let status = match &alarm {
        Alarm::Clear => "ok",
        Alarm::Triggered(code) if *code == 0 => "unidentified",
        Alarm::Triggered(_) => "known",
    };
    println!("{status}");
}
