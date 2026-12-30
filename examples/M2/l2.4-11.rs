let mut items = [Some(2), None, Some(5)].into_iter();
while let Some(item) = items.next() {
    let Some(value) = item else { continue };
    println!("{value}");
}
