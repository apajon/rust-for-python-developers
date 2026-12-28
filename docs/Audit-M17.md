# M17 · Release candidate audit

Base commit 344e76c. The candidate has no published tag. Scope covers both language trees, the static site, the project downloads and the four print volumes.

## Findings and corrections

| Area | Reader risk | Change and evidence |
|---|---|---|
| 0.1 to 0.4 | Running snippets in order nested two projects, mixed working directories and risked overwriting a starter. | Use explicit sibling paths and a disposable library. A clean temporary HOME exercises the module split, verifies 1250 mm, observes A/B/A and distinguishes a formatting failure from a failing unit test. |
| 1.6 and 2.4 | A borrowed text label and a slice appear before formal borrowing. | Give a local reading rule and link to the later concepts by lesson number. |
| 3.7 and 7.3 | Instrumentation could be mistaken for a required public design. | Explain Cell, Rc and RefCell where the test harness uses them and limit them to their actual role. |
| 4.3, 7.4 and 8.8 | Constructor behavior, supplied bus operations and finite validation were implicit. | Clarify the initial count, callback order, editable files and input domain. |
| 0.1 to 9.2 | Completion did not consistently require an explanation. | Add one question and a matching answer per lesson in each language. The answer belongs in volume II. |
| Offline distribution | Exercises were bundled but the executable solutions were separate downloads. The French introduction cited an old test count. | Add a local landing page, separate solutions, a complete robot and M3.zip. Remove the stale count. |
| Print | Extra introductory material pushed a few lines onto a new page during editing. | Shorten the introduction and verify margins, type size, contents links and page density. |

## Evidence

Linux x86_64, rustc 1.101.0, CPython 3.12.16 and Maturin 1.17.1. The executable projects are unchanged from M16. Project suites ran against those downloads, then the source and test files were checked against the repackaged kits. Generated lesson notes changed. The new module 0 shell path was replayed separately.

- 44 Cargo labs for modules 0 through 7 with 148 validation tests per profile, plus 40 diagnostic fixtures. Starter tests intentionally reach unfinished code.
- Eight interop projects with 18 Rust tests and 34 Python cases. Solutions tested in development and after installing each release wheel. Eight additional diagnostics.
- OrbitLab with five core tests in both profiles, 24 Python tests including a 62-scenario differential test. An empty prediction and Rust stubs are expected in the starter.
- 165 non-PyO3 Rust examples checked in their declared context. Negative cases are expected to fail. Other shell blocks receive syntax checks, not a blanket claim of execution.
- Chromium smoke checks for the reader, internal site links, local targets referenced by README, checks for 219 reader pages and analytics isolation. No live external uptime check.
- The four PDFs total 930 pages. Automated checks cover US Letter size, mirrored text bounds, an 8-point minimum, contents destinations and 54 download annotations per course. A sample of pages was rendered for visual inspection.

## How to repeat

Run the build steps in .github/workflows/pages.yml from a clean checkout. After python publish.py run python tools/test_release.py. The optional python tools/test_print.py requires PyMuPDF (tested with 1.26.6). The optional python tools/test_reader.py requires Playwright and Chromium. TEST_CHROME selects an installed browser executable.

## Remaining validation

A real learner should try 0.1, 2.4, 3.5, 8.7 and 9.2 without opening the answers. Record the first unexplained concept at each stop. Repeat the native build on Intel macOS. Print the first six pages on the target printer and check the gutter on both sides. CI on GitHub, physical binding, user comprehension and translation quality cannot be established by a local automated run.
