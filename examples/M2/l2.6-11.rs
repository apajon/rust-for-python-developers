let data = [2, -1, 4, 3];
let mut squares = data.iter().copied()
    .filter(|x| {
        println!("test {x}");
        *x >= 0
    })
    .map(|x| {
        println!("square {x}");
        x * x
    });

println!("ready");
println!("first {:?}", squares.next());
println!("second {:?}", squares.next());
println!("rest {}", squares.sum::<i32>());
