struct Sample { id: u32, value: f64 }

fn accept(m: Sample) -> bool {
    m.value.is_finite()
}

fn main() {
    let m = Sample { id: 12, value: f64::NAN };
    if !accept(m) {
        println!("rejected {}", m.id);
    }
}
