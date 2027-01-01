fn main() {
    let mut bank = [3_u32, 8, 5, 1];
    let (source, destination) = (3, 1);
    let (left, right) = bank.split_at_mut(source);
    left[destination] -= 1;
    right[0] += 1;
    println!("{bank:?}");
}
