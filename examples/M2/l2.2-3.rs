let mut g = Gauge::zero();
g.mm = 1250;
let before = Gauge::meters(&g);
g.reset();
let after = g.into_mm();
println!("{before} puis {after}");
// Réactive pour l’expérience.
// println!("{}", g.meters());
