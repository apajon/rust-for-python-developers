# Contributing to the course

Before editing a lesson or a solution, read the [teaching manifesto](docs/Teaching-manifesto.md).

## Review a teaching change

Start with the last exercise in the preceding lesson. Tell readers which file to keep, what to predict and which observation distinguishes two explanations. Supply any domain equations and units. Keep the complete solution in the solutions volume.

For an intentional failure, reproduce the diagnostic in the starter project. Explain in the solution which line introduces the constraint and which line breaks it. Keep example IDs in the same order across languages. A [new translation](TRANSLATING.md) can start with one lesson.

Run these checks from the repository root with Python 3.12 before building the books. If a translation review is pending, flag it in the PR and follow the translation guide before approving changes.

~~~sh
python3 tools/editorial.py
python3 tools/test_editorial.py
python3 tools/translations.py
~~~

## Preview with Python 3.12 and uv

~~~sh
uv run --no-project --python 3.12 --with reportlab==4.4.10 --with pygments==2.21.0 python publish.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory _site
~~~

Open http://127.0.0.1:8000/ or _site/index.html. Each lesson and solution has a separate page. The language link goes to the matching page in the other language. The four offline books are built as HTML and PDF in editions/. Download _site/en/books.zip or _site/fr/livres.zip for a complete language pair. Print each volume separately at actual size on US Letter paper, duplex, flipping on the long edge. Include the cover as page one for mirrored binding margins.

## GitHub Pages

The [release guide](docs/Releasing.md) covers Pages, previews and stable editions.

Select GitHub Actions under Settings > Pages. Run the Livre et site workflow from main. Subsequent pushes to main publish the generated site. Pull requests only build and test.

The workflow checks lesson pairs, links and Python reference tests. It also compiles the shared examples, verifies expected errors and tests all eight PyO3 labs and OrbitLab with installed wheels on Linux. See [example validation](examples/README.md). See [OrbitLab](projects/orbitlab/README.md) for native build commands.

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

## Published site

The reader links to Adrien's Buy Me a Coffee page. The link is local markup. No payment widget loads on page view. GitHub reads the sponsor handle from .github/FUNDING.yml.

The publication workflow uses the repository Actions variable `CF_WEB_ANALYTICS_TOKEN` for the Cloudflare Web Analytics site registered as `apajon.github.io`. Use the public beacon identifier from that site, never an API token. Filter Cloudflare by the path prefix `/rust-for-python-developers/` to distinguish this course from other projects on the same hostname. Page views do not measure direct PDF downloads.

Ordinary builds, pull requests and downloadable books have no analytics script. Only the main deployment adds the beacon to the interactive HTML pages before upload. A missing variable disables analytics. A malformed nonempty value fails validation. Run `python tools/test_pages_analytics.py` after building for an isolated test with a dummy value.
