struct Sample { id: u32, value: f64 }

enum Decision {
    Stored,
    Rejected(Sample),
}

fn submit(db: &mut Vec<Sample>, m: Sample) -> Decision {
    if !m.value.is_finite() {
        return Decision::Rejected(m);
    }
    db.push(m);
    Decision::Stored
}

fn main() {
    let mut db = Vec::new();
    let m = Sample { id: 12, value: f64::NAN };
    match submit(&mut db, m) {
        Decision::Stored => println!("stored"),
        Decision::Rejected(original) => println!("{}", original.id),
    }
    assert!(db.is_empty());
}
