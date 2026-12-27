struct Pair<T> { left:T, right:T }
fn left<T>(p:Pair<T>)->T { p.left }
