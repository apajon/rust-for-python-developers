fn main() {
    enum Kind {
        Update,
        Change,
        Rise,
        Fall,
    }
    let _n = match Kind::Update {
        Kind::Update => 0,
        Kind::Change => 1,
        Kind::Rise => 2,
    };
}
