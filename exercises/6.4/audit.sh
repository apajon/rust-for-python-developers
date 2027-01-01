#!/bin/sh
set -eu
cargo fmt --check
cargo clippy --locked --offline --all-targets --all-features -- -D warnings
cargo test --locked --offline
cargo test --locked --offline --features diagnostics
cargo test --locked --offline --release
RUSTDOCFLAGS="-D warnings" cargo doc --locked --offline --no-deps
