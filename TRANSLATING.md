# Translation guide

French is the editorial source. Stable IDs are listed in curriculum/lessons.toml. Translate a lesson and its solution together. For example, copy content/fr/lessons/M2/2.2.md and content/fr/solutions/M2/2.2.md to the matching paths in content/en/.

Keep IDs, type names, function names and exercise inputs unchanged. Translate prose only. Keep the same ordered {{example ...}} references across languages. The lesson title starts with a single #. Use ## for section titles, one line per paragraph and shared references for code. Solutions inherit the lesson title.

Run python publish.py in the prepared environment and inspect both pages. Review the compiler diagnostics and numerical examples before merging. The build requires a complete pair for every ID in each published language. Run python tools/test_reader.py with Playwright and Chromium to verify language switching.

To introduce another language, add it to the curriculum, supply modules.txt and extend the interface text and language menu in tools/web.py and templates/reader.js. Extend BOOKS in tools/book.py and supply the reading guide, references and SmartBool appendix. Keep the commands in the shared project README. Use --approve books to review this material separately.

## Review a change

Run `python tools/translations.py` from the repository root with Python 3.12. This read-only check compares the current files with the M4 baseline and subsequent editorial decisions in `translations/en.json`. Git history is optional. Line endings are normalized. The manifest tracks each module title separately and groups each lesson with its answer key. Shared examples are tracked by filename and content in every unit that uses them.

For example, `Review 2.1: lessons/fr` means the French lesson changed. A line ending in `solutions/en` identifies an English answer edit. A filename under `examples` identifies shared code. Check instructions, output, diagrams and answer keys in both languages. An unchanged translation can be correct after a spelling fix. A hash cannot establish that two explanations mean the same thing.

1. Run the check and review the reported changes against the last accepted edition in Git.
2. Update the affected text, run `python publish.py` and inspect the rendered pages in both languages.
3. Only after reviewing both the lesson and its solution, run `python tools/translations.py --approve 2.1`. For the module title alone use `--approve M2`. Multiple explicit IDs are accepted.
4. Review `git diff -- translations/en.json` and commit the manifest with the corresponding changes.

A nonzero exit means outstanding reviews or invalid input. A partial approval is saved even if other reviews remain. Missing files and mismatched code references must be repaired first. New curriculum IDs require both languages. For a retired ID remove its pages and curriculum entry and approve its removal explicitly. Never regenerate the baseline in CI.

The Pages workflow checks translations before installing build dependencies. Pending reviews block deployment. Local preview remains available during editing. To exercise the checker without modifying your files run `python tools/test_translations.py`.
