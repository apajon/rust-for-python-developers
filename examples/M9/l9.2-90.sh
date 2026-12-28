source .venv/bin/activate
uv pip install maturin==1.17.1
cargo check --locked --manifest-path native/Cargo.toml
(cd native && maturin develop --locked)
python -m unittest discover -s tests -k test_initial
