uv sync --locked --no-install-project --python 3.12
source .venv/bin/activate
cargo check --locked --all-targets --features python
maturin develop --locked
python -I -c 'import atelier_native as m; print(m.LESSON, m.__file__)'
