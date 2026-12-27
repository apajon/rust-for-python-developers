fn level(v: i32) -> u8 {
    match v {
        n if n < 0 => 0,
        0 => 1,
        n if n > 0 => 2,
    }
}
