'scan: for row in 0..3 {
    for col in 0..4 {
        if col == 0 { continue; }
        println!("{row}, {col}");
        if col == 2 { break 'scan; }
    }
}
