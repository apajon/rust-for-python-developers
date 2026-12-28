cd ~/rust_training/sonde
cargo build
cargo build --release

# Pause: A -> B (src/main.rs)
cargo check
./target/debug/sonde
cargo run
./target/release/sonde
