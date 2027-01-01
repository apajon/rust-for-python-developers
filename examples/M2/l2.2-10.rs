struct Scale {
    factor: f64,
}

impl Scale {
    fn from_percent(p: f64) -> Self {
        Self { factor: p / 100.0 }
    }

    fn apply(&self, raw: f64) -> f64 {
        self.factor * raw
    }

    fn adjust(&mut self, delta: f64) {
        self.factor += delta;
    }
}

fn main() {
    let mut scale = Scale::from_percent(50.0);
    let before = scale.apply(8.0);
    scale.adjust(0.25);
    println!("{before} {}", scale.apply(8.0));
}
