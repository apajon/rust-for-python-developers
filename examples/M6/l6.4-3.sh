cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo test --release --locked
cargo test --doc --locked
cargo doc --no-deps
