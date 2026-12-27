mkdir -p ~/rust_training
cd ~/rust_training
cargo new hello_rust --edition 2024
cd hello_rust
cat Cargo.toml
cargo build
./target/debug/hello_rust
