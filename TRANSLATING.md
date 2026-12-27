# Translate the course

English and French are published today. Pull requests in other languages are welcome. A single translated lesson or solution is enough to get started. You can work from either edition. French is the editorial reference when the two differ.

## Start a new language

1. Choose a lesson from [the English sources](content/en/lessons) or [the French sources](content/fr/lessons). Check open pull requests for work on the same lesson.
2. Copy the file to `translations/drafts/<language>/lessons/M<number>/<id>.md`. For example, a Spanish version of 2.2 goes in `translations/drafts/es/lessons/M2/2.2.md`. Use a language tag such as `es`, `de` or `pt-BR`.
3. Translate the prose and headings. Keep the lesson ID, code identifiers, exercise inputs and ordered `{{example ...}}` markers. Keep a single title starting with `# ` and section headings starting with `## `. Write one paragraph per line.
4. Open a pull request naming the language and lesson. Mention the edition you used and any terminology you would like reviewed. A solution may follow in another PR under `translations/drafts/es/solutions/M2/2.2.md`. Solutions inherit their lesson title.

You can submit a translation entirely through GitHub. Local validation is optional. From the repository root run `python tools/translations.py` with Python 3.12 to check draft paths and references. Drafts do not change the published site, book builds or English review manifest. Leave the curriculum, build scripts and approval records to maintainers.

## Correct an existing edition

Edit the corresponding file under `content/en/` or `content/fr/`. Include the lesson number in your PR. A changed source can trigger a review request. A maintainer checks the paired page and records approval before publication.

## Maintainer checklist

Promote a new language once its lessons, solutions, module labels, reading guide and reference pages have been reviewed. Add the language to the curriculum, reader navigation, search, book configuration, lab exports, review tooling and tests together. Verify direct links and offline downloads before listing it in the README. Use `--approve books` to review the current editions’ introductory material separately.

## Review a change

Run `python tools/translations.py` from the repository root with Python 3.12. This read-only check compares the current files with the M4 baseline and subsequent editorial decisions in `translations/en.json`. Git history is optional. Line endings are normalized. The manifest tracks each module title separately and groups each lesson with its answer key. Shared examples are tracked by filename and content in every unit that uses them.

For example, `Review 2.1: lessons/fr` means the French lesson changed. A line ending in `solutions/en` identifies an English answer edit. A filename under `examples` identifies shared code. Check instructions, output, diagrams and answer keys in both languages. An unchanged translation can be correct after a spelling fix. A hash cannot establish that two explanations mean the same thing.

1. Run the check and review the reported changes against the last accepted edition in Git.
2. Update the affected text, run `python publish.py` and inspect the rendered pages in both languages.
3. Only after reviewing both the lesson and its solution, run `python tools/translations.py --approve 2.1`. For the module title alone use `--approve M2`. Multiple explicit IDs are accepted.
4. Review `git diff -- translations/en.json` and commit the manifest with the corresponding changes.

A nonzero exit means outstanding reviews or invalid input. A partial approval is saved even if other reviews remain. Missing files and mismatched code references must be repaired first. New curriculum IDs require both languages. For a retired ID remove its pages and curriculum entry and approve its removal explicitly. Never regenerate the baseline in CI.

The Pages workflow checks translations before installing build dependencies. Pending reviews block deployment. Local preview remains available during editing. To exercise the checker without modifying your files run `python tools/test_translations.py`.
