for text in ["Aé", "Ae\u{301}"] {
    println!("{:02X?}", text.as_bytes());
    for (byte, ch) in text.char_indices() {
        println!("{byte} {ch:?}");
    }
    for end in 0..=text.len() {
        println!("{end} {:?}", text.get(..end));
    }
}
