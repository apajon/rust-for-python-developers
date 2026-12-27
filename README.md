# Rust for Python Developers

[Français](README.fr.md) · [Translation guide](TRANSLATING.md)

A practical course for Python engineers learning Rust. Build a planar robot model, work through ownership and borrowing, and expose an event-driven Rust component to Python with PyO3 and Maturin.

The French edition includes 54 lessons, a separate answer book and printable PDFs. The English preview covers [lesson 2.1](content/en/lessons/M2/2.1.md) and its solution. English books are not available yet.

## Preview with Python 3.12 and uv

~~~sh
uv run --no-project --python 3.12 --with reportlab==4.4.10 python publish.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory _site
~~~

Open http://127.0.0.1:8000/ or _site/index.html. Each lesson and solution has a separate page. The language switch appears only when a translation exists. The French offline books are built in editions/.

## GitHub Pages

Select GitHub Actions under Settings > Pages. Run the Livre et site workflow from main. Subsequent pushes to main publish the generated site. Pull requests only build and test.

The workflow checks lesson pairs, links and Python reference tests. It also compiles the shared examples, verifies expected errors and tests two installed Python wheels on Linux. See [example validation](examples/README.md). See [SmartValue](projects/smartvalue/README.md) for native build commands.
