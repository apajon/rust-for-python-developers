set -eu
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --locked
cargo test --release --locked
cargo test --doc --locked
cargo doc --no-deps --locked
