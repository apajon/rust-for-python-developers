fn main() {
    enum Outcome {
        Inserted,
        Ignored,
        Invalid,
    }
    let _ok = match Outcome::Inserted {
        Outcome::Inserted => true,
        Outcome::Ignored => false,
    };
}
