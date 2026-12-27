pub fn command(c: u8) -> &'static str {
    match c {
        0 => "Stop",
        1 => "Start",
        2 => "Reset",
        3 | 4 => "Configuration",
        10..=19 => "Motion",
        _ => "Unknown",
    }
}
pub fn state(p: (bool, bool, bool)) -> &'static str {
    match p {
        (_, true, _) => "Fault",
        (false, false, true) => "Inconsistent",
        (false, false, false) => "Disabled",
        (true, false, true) => "Moving",
        (true, false, false) => "Ready",
    }
}
pub fn quadrant(p: (i32, i32)) -> &'static str {
    match p {
        (0, 0) => "Origin",
        (_, 0) => "X",
        (0, _) => "Y",
        (x, y) if x > 0 && y > 0 => "I",
        (x, y) if x < 0 && y > 0 => "II",
        (x, y) if x < 0 && y < 0 => "III",
        _ => "IV",
    }
}
pub fn vector(v: [i32; 3]) -> &'static str {
    match v {
        [0, 0, 0] => "Null",
        [_, 0, 0] => "X",
        [0, _, 0] => "Y",
        [0, 0, _] => "Z",
        [_, _, 0] => "XY",
        [_, 0, _] => "XZ",
        [0, _, _] => "YZ",
        _ => "General",
    }
}
