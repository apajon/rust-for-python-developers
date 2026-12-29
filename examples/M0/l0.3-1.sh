cd ~/rust_training/hello_rust
cargo build --release
./target/release/hello_rust
ls -lh target/{debug,release}/hello_rust
file target/release/hello_rust
