# Rust for Python Developers

[![GitHub Pages](https://img.shields.io/badge/GitHub_Pages-Read_online-00685F?style=for-the-badge&logo=github)](https://apajon.github.io/rust-for-python-developers/)
[![Course PDF](https://img.shields.io/badge/PDF-Course-B7461D?style=for-the-badge)](https://apajon.github.io/rust-for-python-developers/en/Course.pdf)
[![HTML book](https://img.shields.io/badge/HTML-Course-173747?style=for-the-badge&logo=html5&logoColor=white)](https://apajon.github.io/rust-for-python-developers/en/Course.html)
[![Offline books](https://img.shields.io/badge/Offline-Books_%2B_labs-356C97?style=for-the-badge)](#books)

**Available languages** · [English](https://apajon.github.io/rust-for-python-developers/en/) · [French](https://apajon.github.io/rust-for-python-developers/fr/)  |  [All books and solutions](#books) · [Contribute a translation](TRANSLATING.md)

[![Latest release including previews](https://img.shields.io/github/v/release/apajon/rust-for-python-developers?include_prereleases&label=release)](https://github.com/apajon/rust-for-python-developers/releases)
[![Build](https://github.com/apajon/rust-for-python-developers/actions/workflows/pages.yml/badge.svg?branch=main)](https://github.com/apajon/rust-for-python-developers/actions/workflows/pages.yml)
[![Rust 2024](https://img.shields.io/badge/Rust-2024-B7461D?logo=rust)](https://apajon.github.io/rust-for-python-developers/en/lessons/0.1.html)
[![Python 3.12+](https://img.shields.io/badge/Python-3.12%2B-356C97?logo=python&logoColor=white)](https://apajon.github.io/rust-for-python-developers/en/lessons/8.1.html)
[![PyO3 + Maturin](https://img.shields.io/badge/PyO3-Maturin-00685F)](https://apajon.github.io/rust-for-python-developers/en/lessons/8.2.html)
[![EN / FR](https://img.shields.io/badge/54_lessons-EN_%2F_FR-173747)](https://apajon.github.io/rust-for-python-developers/en/)
[![CC BY-SA 4.0](https://img.shields.io/badge/CC_BY--SA-4.0-00685F)](LICENSE.md)
[![MIT](https://img.shields.io/badge/Code-MIT-173747)](LICENSES/MIT.txt)

<img align="right" src="templates/arm.svg" width="29%" alt="Two-joint planar robot arm">

**You can already build the Python version. Which part belongs in Rust, and who should own the data?**

Start with the trajectory of a robot arm. Learn to spot an unnecessary copy, read a compiler diagnostic and decide when to borrow a measurement or keep a snapshot. Finish by importing your own Rust class into Python.

The course assumes you are comfortable with Python. No prior Rust, C++ or ROS experience is required.

<br clear="right">

## Choose your starting point

| Your goal | Start here |
|---|---|
| Get started with Rust | [0.1 · Install the toolchain and check your target](https://apajon.github.io/rust-for-python-developers/en/lessons/0.1.html) |
| Test a robotics calculation | [1.7 · Check a Jacobian with finite differences](https://apajon.github.io/rust-for-python-developers/en/lessons/1.7.html) |
| Understand the borrow checker | [3.4 · Explain why a reference cannot preserve a past reading](https://apajon.github.io/rust-for-python-developers/en/lessons/3.4.html) |
| Build a Python extension | [8.2 · Import a Rust function with PyO3 and Maturin](https://apajon.github.io/rust-for-python-developers/en/lessons/8.2.html) |

## Final project · OrbitLab

[Start OrbitLab](https://apajon.github.io/rust-for-python-developers/Rust-M16-Exercises.zip) · [Worked solution](https://apajon.github.io/rust-for-python-developers/Rust-M16-Solutions.zip)

A satellite reports whether it is in shadow. Two consecutive samples show darkness. Does that mean two eclipses? How many times does the callback run? Which version does the last line print?

```python
from orbitlab_native import EclipseTracker

orbit = EclipseTracker(False)
orbit.on_transition(lambda event: print(event.was_in_shadow, event.in_shadow))

for value in (True, True, False):
    orbit.observe(value)

print(orbit.version)
```

In the [final project](https://apajon.github.io/rust-for-python-developers/en/lessons/9.1.html), you define what counts as a revision, then compare a Python implementation and a Rust extension across 62 scenarios. Build the module above [from source](projects/orbitlab/README.md).

<a id="books"></a>

## Books and offline practice

Use [GitHub Releases](https://github.com/apajon/rust-for-python-developers/releases) for a fixed edition with matching labs and SHA-256 checksums. The links below follow the latest changes on main.

Extract the entire ZIP and open `index.html`. Follow 54 lessons through 52 independent labs and one two-part capstone. Keep your work in `exercises/` and compare it with the runnable projects in `solutions/` when ready. The optional `M3.zip` contains 47 ownership experiments.

Read offline without installing anything. Install stable Rust for the labs. Prepare uv, CPython 3.12 and the native dependencies online before attempting the Python modules offline.

Exercises and solutions share lesson numbers across two separate volumes. The PDFs use mirrored margins for double-sided US Letter printing.

| Language | Course | Solutions | Both volumes |
|---|---|---|---|
| [English](https://apajon.github.io/rust-for-python-developers/en/) | [PDF](https://apajon.github.io/rust-for-python-developers/en/Course.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/en/Course.html) | [PDF](https://apajon.github.io/rust-for-python-developers/en/Solutions.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/en/Solutions.html) | [Download ZIP](https://apajon.github.io/rust-for-python-developers/en/books.zip) |
| [French](https://apajon.github.io/rust-for-python-developers/fr/) | [PDF](https://apajon.github.io/rust-for-python-developers/fr/Cours.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/fr/Cours.html) | [PDF](https://apajon.github.io/rust-for-python-developers/fr/Corriges.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/fr/Corriges.html) | [Download ZIP](https://apajon.github.io/rust-for-python-developers/fr/livres.zip) |

**[Module 3 lab kit](https://apajon.github.io/rust-for-python-developers/Rust-M8-Labs.zip)** · Unzip and open `M3/index.html`. Of the 47 programs, 14 deliberately fail to compile. Predict the diagnostic before checking the answer key.

## Help translate the course

Pull requests are welcome, from a small correction to the first lesson in a new language. [Start with one lesson](TRANSLATING.md) and tell us which language you’re working on.

## Reuse the material

[Course and illustrations under CC BY-SA 4.0](LICENSE.md) · [Code and examples under MIT](LICENSES/MIT.txt)

## Support the course

If a lesson helped you get unstuck, you can buy Adrien Pajon a coffee or [report a confusing passage](https://github.com/apajon/rust-for-python-developers/issues/new) with the lesson number and language.

[![Buy Me a Coffee](https://img.shields.io/badge/Buy_Me_a_Coffee-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=161616)](https://buymeacoffee.com/adrienpajon)

[Contribute](CONTRIBUTING.md) · [Translations](TRANSLATING.md) · [Licensing](LICENSE.md)

## From a failing test to a moving robot

[Download the starter projects](https://apajon.github.io/rust-for-python-developers/Rust-M10-Exercises.zip) or open [exercises](exercises). Each folder is an independent Rust 2024 package. No external crates are needed. The archive includes English and French lesson notes.

```sh
cd 1.3
cargo check --tests
cargo test --test validation distance -- --exact
```

Expect the first run to fail at a deliberate `todo!()`. Build up from `square` to the distance between two points. By lesson 1.7 you will check a robot Jacobian against numerical derivatives. Compare your work with the [separate solution kit](https://apajon.github.io/rust-for-python-developers/Rust-M10-Solutions.zip) in a different directory.

## Build a sensor registry

[Module 2 exercises](https://apajon.github.io/rust-for-python-developers/Rust-M11-Exercises.zip) · [Worked solutions](https://apajon.github.io/rust-for-python-developers/Rust-M11-Solutions.zip)

Turn a robot trajectory tuple into a named report, then build a registry that keeps the latest valid sample for each sensor. Work through eight independent Cargo projects, each with a compiler experiment. Start in `2.1` with `cargo test --test validation fields`. By `2.8`, you decide how to organize validation, updates and batch processing.

## Follow the owner through each call

[Module 3 exercises](https://apajon.github.io/rust-for-python-developers/Rust-M12-Exercises.zip) · [Worked solutions](https://apajon.github.io/rust-for-python-developers/Rust-M12-Solutions.zip)

Predict a compiler diagnostic, reproduce it in isolation and repair it without changing the contract. Trace who owns a buffer, split a mutable slice safely and measure when a guard is dropped. Finish with a text container that lends views and hands back its allocation. In `3.8`, start with `cargo test --test validation view`.

The combined offline Module 3 kit (M3.zip) also includes these projects under separate Exercises and Solutions directories alongside the standalone rustc experiments.

## Design a generic API and protect its state

[Modules 4 and 5 exercises](https://apajon.github.io/rust-for-python-developers/Rust-M13-Exercises.zip) · [Worked solutions](https://apajon.github.io/rust-for-python-developers/Rust-M13-Solutions.zip)

Which operations really need equality? Can one interface serve different sensor types? What remains in a registry after an update fails? Explore these questions in nine Cargo projects. Start in `4.1` with `cargo test --test validation boolean`. In `5.4`, try to break a registry that reports the right error while quietly changing its contents.

## Publish an API and deliver synchronous events

[Modules 6 and 7 exercises](https://apajon.github.io/rust-for-python-developers/Rust-M14-Exercises.zip) · [Worked solutions](https://apajon.github.io/rust-for-python-developers/Rust-M14-Solutions.zip)

Split a registry into modules and test it as an external client. Check an optional Cargo feature and run a local audit. Then connect stateful callbacks to a boolean signal. Predict the full event log before running the seven-event trace in `7.4`.

Each numbered folder is an independent library. Run commands beside its own Cargo.toml. In `6.1`, start with `cargo test --test validation create`. The local audit in `6.4` uses rustfmt and Clippy.

## Build and install a native Python extension

[Module 8 exercises](https://apajon.github.io/rust-for-python-developers/Rust-M15-Exercises.zip) · [Worked solutions](https://apajon.github.io/rust-for-python-developers/Rust-M15-Solutions.zip)

Use stable Rust, uv and standard CPython 3.12. Each of the eight folders has its own environment, Rust tests, pytest suite and locked dependencies. The first setup needs network access. The offline books include sources, not a prebuilt toolchain or dependency cache.

From the extracted 8.1 folder on macOS or Linux, run

```sh
uv sync --locked --no-install-project --python 3.12
source .venv/bin/activate
maturin develop --locked
python -I -c 'import atelier_native as m; print(m.LESSON, m.__file__)'
```

Complete the Rust stubs. Run `cargo test --locked`, rebuild with `maturin develop --locked` and run `python -I -m pytest -q tests/test_api.py`. Use a fresh environment for every lesson. The final lab builds a release wheel and tests a clean installation.
