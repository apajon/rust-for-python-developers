#[derive(Debug, PartialEq)]
enum Failure { Missing(u32), Duplicate(u32), NonFinite }
