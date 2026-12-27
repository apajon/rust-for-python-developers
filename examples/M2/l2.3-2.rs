enum Reading {
    Waiting,
    Ready(f64),
    Fault { code: u16, retry: bool },
}
fn display(r: Reading) {
    match r {
        Reading::Waiting => println!("attente"),
        Reading::Ready(v) => println!("{v} V"),
        Reading::Fault { code, retry } => {
            println!("erreur {code}, reprise {retry}");
        }
    }
}
