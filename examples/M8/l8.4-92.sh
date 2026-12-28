cargo test --locked --test validation
maturin develop --locked
python -I -m pytest -q tests/test_api.py
