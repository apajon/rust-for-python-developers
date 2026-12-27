let mut n = 0;
let twice = loop {
    n += 1;
    if n == 5 { break 2*n; }
};
