# Translation guide

French is the editorial source. Stable IDs are listed in curriculum/lessons.toml. Translate a lesson and its solution together. For example, copy content/fr/lessons/M2/2.2.md and content/fr/solutions/M2/2.2.md to the matching paths in content/en/.

Keep IDs, type names, function names and exercise inputs unchanged. Translate prose only. Keep the same ordered {{example ...}} references across languages. The lesson title starts with a single #. Use ## for section titles, one line per paragraph and shared references for code. Solutions inherit the lesson title.

Run python publish.py in the prepared environment and inspect both pages. Review the compiler diagnostics and numerical examples before merging. The build requires a complete pair for every ID in each published language. Run python tools/test_reader.py with Playwright and Chromium to verify language switching.

To introduce another language, add it to the curriculum, supply modules.txt and extend the interface text and language menu in tools/web.py and templates/reader.js. Book templates currently target French only.
