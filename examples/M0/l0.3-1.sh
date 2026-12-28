cd ~/rust_training/hello_rust
cargo build
cargo build --release
ls -lh target/{debug,release}/hello_rust
file target/release/hello_rust
cat Cargo.lock
git status --short
