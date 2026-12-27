#[derive(Debug, PartialEq)]
struct Record {
    write: u64,
    version: u64,
    old: bool,
    new: bool,
    kind: Kind,
}
