fn meters(raw: i16, offset: i16) -> f64 {
    let mm = {
        let a = i32::from(raw);
        let b = i32::from(offset);
        a + b
    };
    f64::from(mm) / 1000.0
}
