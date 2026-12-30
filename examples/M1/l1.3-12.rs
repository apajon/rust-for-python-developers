let last = 254_u8;
let mut current = last;
for updates in 1..=256 {
    current = current.wrapping_add(1);
    if updates <= 3 || updates == 256 {
        println!("{updates}: {current}, changed = {}", last != current);
    }
}
