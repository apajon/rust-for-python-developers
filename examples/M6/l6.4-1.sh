cargo generate-lockfile
cargo fetch --locked
cargo test --offline --locked
