(cd native && maturin develop --locked --release)
python -m unittest discover -s tests -v
python demo.py
python bench.py
