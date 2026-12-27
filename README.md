# Rust for Python Developers

[Français](README.fr.md) · [Translation guide](TRANSLATING.md)

A practical course for Python engineers learning Rust. Build a planar robot model, work through ownership and borrowing, and expose an event-driven Rust component to Python with PyO3 and Maturin.

Both the English and French sites include 54 lessons and 54 separate solutions. Open _site/en/index.html or _site/fr/index.html after building. Both languages include separate printable course and solution volumes.

## Preview with Python 3.12 and uv

~~~sh
uv run --no-project --python 3.12 --with reportlab==4.4.10 --with pygments==2.21.0 python publish.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory _site
~~~

Open http://127.0.0.1:8000/ or _site/index.html. Each lesson and solution has a separate page. The language link goes to the matching page in the other language. The four offline books are built as HTML and PDF in editions/. Download _site/en/books.zip or _site/fr/livres.zip for a complete language pair. Print each volume separately at actual size on US Letter paper, duplex, flipping on the long edge. Include the cover as page one for mirrored binding margins.

## GitHub Pages

Select GitHub Actions under Settings > Pages. Run the Livre et site workflow from main. Subsequent pushes to main publish the generated site. Pull requests only build and test.

The workflow checks lesson pairs, links and Python reference tests. It also compiles the shared examples, verifies expected errors and tests two installed Python wheels on Linux. See [example validation](examples/README.md). See [SmartValue](projects/smartvalue/README.md) for native build commands.

## Reader

Press / to search lesson titles, explanations and examples. Solutions are intentionally excluded from search. Use Escape to close the dialog or the mobile menu. Completion is manual. Progress is shared by lesson ID across translations, with a separate last lesson per language. The theme and progress stay in browser storage on the same origin. Clearing site data removes them. Use HTTP for reliable persistence across pages. No third-party scripts or remote fonts are needed.

Pygments generates highlighted HTML at build time. Change templates/site.css, templates/reader.js and tools/web.py to customize the reader independently from the print edition.

Optional Chromium test after building the site, in a Python environment with Playwright installed:

~~~sh
python -m playwright install chromium
python tools/test_reader.py
~~~

Set TEST_CHROME to an existing Chromium executable to skip the installation. These checks run locally and are independent of the Pages workflow.

## Translation checks

Run `python tools/translations.py` to identify changes since the last bilingual review. Pending reviews block the Pages workflow. See the [translation guide](TRANSLATING.md) for selective approval and local tests.

## Offline module 3

Extract _site/Rust-M8-Labs.zip and open M3/index.html. With stable Rust installed, all programs work offline. Folders starting with l3 contain lesson examples and s3 folders contain solutions. Some snippets need surrounding definitions or a main function. The l3.8-2 harness supplies a working container, so attempt the workshop before opening that file. Diagnostics are excerpts from rustc 1.101.0. Line numbers may differ in your own files.
