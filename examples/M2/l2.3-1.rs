enum Reading {
    Offline,
    Valid(f64),
    Fault { code: u16 },
}
fn describe(r: Reading) {
    match r {
        Reading::Offline => println!("absent"),
        Reading::Valid(v) => println!("{v}"),
        Reading::Fault { code } => println!("E{code}"),
    }
}
