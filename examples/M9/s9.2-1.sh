cd orbitlab
cargo test --manifest-path core/Cargo.toml
uv venv --python 3.12 .venv
source .venv/bin/activate
uv pip install "maturin==1.17.1"
(cd native && maturin develop --release)
python -m unittest discover -s tests
python demo.py
python bench.py
