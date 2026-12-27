let expected = 42;
let label = match 10 {
    x if x == expected => "égal",
    _ => "autre",
};
