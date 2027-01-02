# Rust for Python Developers

[![GitHub Pages](https://img.shields.io/badge/GitHub_Pages-Read_online-00685F?style=for-the-badge&logo=github)](https://apajon.github.io/rust-for-python-developers/)
[![Course PDF](https://img.shields.io/badge/PDF-Course-B7461D?style=for-the-badge)](https://apajon.github.io/rust-for-python-developers/en/Course.pdf)
[![HTML book](https://img.shields.io/badge/HTML-Course-173747?style=for-the-badge&logo=html5&logoColor=white)](https://apajon.github.io/rust-for-python-developers/en/Course.html)
[![Offline books](https://img.shields.io/badge/Offline-Books_%2B_labs-356C97?style=for-the-badge)](#books)

[![Latest release including previews](https://img.shields.io/github/v/release/apajon/rust-for-python-developers?include_prereleases&label=release)](https://github.com/apajon/rust-for-python-developers/releases)
[![Build](https://github.com/apajon/rust-for-python-developers/actions/workflows/pages.yml/badge.svg?branch=main)](https://github.com/apajon/rust-for-python-developers/actions/workflows/pages.yml)
[![Rust 2024](https://img.shields.io/badge/Rust-2024-B7461D?logo=rust)](https://apajon.github.io/rust-for-python-developers/en/lessons/0.0.html)
[![Python 3.12+](https://img.shields.io/badge/Python-3.12%2B-356C97?logo=python&logoColor=white)](https://apajon.github.io/rust-for-python-developers/en/lessons/8.1.html)
[![PyO3 + Maturin](https://img.shields.io/badge/PyO3-Maturin-00685F)](https://apajon.github.io/rust-for-python-developers/en/lessons/8.2.html)
[![EN / FR](https://img.shields.io/badge/56_lessons-EN_%2F_FR-173747)](https://apajon.github.io/rust-for-python-developers/en/)
[![CC BY-SA 4.0](https://img.shields.io/badge/CC_BY--SA-4.0-00685F)](LICENSE.md)
[![MIT](https://img.shields.io/badge/Code-MIT-173747)](LICENSES/MIT.txt)

[![Start the course online](templates/start-course.svg)](https://apajon.github.io/rust-for-python-developers/)

**Read in [English](https://apajon.github.io/rust-for-python-developers/en/) or [French](https://apajon.github.io/rust-for-python-developers/fr/)** · [Download the books](#books) · [Get the exercises](#exercise-downloads)

## About the course

<img align="right" src="templates/arm.svg" width="27%" alt="Two-link planar robot arm used in the kinematics workshop">

**Rust for Python Developers is a free, open-source course for experienced Python developers learning Rust, from their first compiled program to a native Python extension.**

The course uses familiar Python concepts to introduce Rust’s type system, ownership model and approach to software design. Each lesson combines explanations and commented examples with exercises, tests and questions. A separate volume contains worked solutions.

You’ll calculate the motion of a robot arm, build a registry of sensor readings and deliver events to Python callbacks. Along the way, you’ll learn how Rust decides which code can compile and how those decisions shape an API.

No previous experience with Rust, C, C++ or robotics is required.

<br clear="right">

## Course at a glance

| Course feature | Details |
|---|---|
| Curriculum | 56 lessons across 10 modules |
| Practice | 52 guided projects and a two-part capstone |
| Ownership lab | 63 additional compiler experiments |
| Editions | English and French, each with a course book and a solutions volume |
| Formats | Online reader, offline HTML and printable PDF |
| Tools | Stable Rust, edition 2024, CPython 3.12, uv, PyO3 and Maturin |

## Learning objectives

By the end of the course, you should be able to:

- Write idiomatic Rust and explain compiler diagnostics about ownership, borrowing and lifetimes.
- Design reusable APIs with structs, enums, generics and traits.
- Model missing values and failures explicitly, then test and document a library’s public behavior.
- Implement synchronous callbacks and reason about the lifetime of each subscription.
- Expose a Rust library to Python, build a wheel and identify where data is copied.
- Review handwritten and AI-generated Rust for unnecessary allocations, hidden failure modes and incorrect assumptions about ownership.

## Prerequisites

You should be comfortable with Python functions, classes, type annotations, exceptions and collections. Familiarity with unit tests, Git and a terminal will help. Module 0 covers installation and setup on macOS and Linux.

## Curriculum

### Part I · Rust fundamentals

Start with the compiler and work up to representing a robot’s joints, motion and sensor readings.

| Module | Topics | Practical application |
|---|---|---|
| [0 · Environment](https://apajon.github.io/rust-for-python-developers/en/lessons/0.0.html) | Rustup, Cargo, build profiles and diagnostics | Build and test a first program |
| [1 · Language fundamentals](https://apajon.github.io/rust-for-python-developers/en/lessons/1.1.html) | Types, functions, control flow and pattern matching | Compute planar robot kinematics |
| [2 · Data structures](https://apajon.github.io/rust-for-python-developers/en/lessons/2.1.html) | Structs, enums, strings and collections | Store the latest reading per sensor |

### Part II · Memory and software design

Follow a value through a program, then design interfaces that make ownership and failure explicit.

| Module | Topics | Practical application |
|---|---|---|
| [3 · Ownership](https://apajon.github.io/rust-for-python-developers/en/lessons/3.1.html) | Moves, borrowing, lifetimes and destruction | Lend a view into a buffer and transfer its contents |
| [4 · Abstraction](https://apajon.github.io/rust-for-python-developers/en/lessons/4.1.html) | Generics, traits and dispatch | Design a generic versioned container |
| [5 · Error handling](https://apajon.github.io/rust-for-python-developers/en/lessons/5.1.html) | Option, Result and error propagation | Reject invalid writes while preserving registry state |

### Part III · Libraries and interoperability

Turn individual functions into a tested library and make it available to Python callers.

| Module | Topics | Practical application |
|---|---|---|
| [6 · Library design](https://apajon.github.io/rust-for-python-developers/en/lessons/6.1.html) | Modules, visibility, features and tests | Audit a library’s public API |
| [7 · Events](https://apajon.github.io/rust-for-python-developers/en/lessons/7.1.html) | Closures, captures and synchronous callbacks | Notify subscribers when a signal changes |
| [8 · Python integration](https://apajon.github.io/rust-for-python-developers/en/lessons/8.1.html) | PyO3, data conversion, the GIL and Maturin | Build and install a native extension |

### Part IV · Capstone project

[9 · OrbitLab](https://apajon.github.io/rust-for-python-developers/en/lessons/9.1.html) brings the earlier modules together. Define a behavioral contract, implement it in Rust and compare the installed extension with a Python reference.

## Teaching approach

What happens if a Python callback unsubscribes itself while Rust is calling it? In [lesson 8.7](https://apajon.github.io/rust-for-python-developers/en/lessons/8.7.html), you remove the last Python name for a listener, trigger two notifications and watch when the listener disappears. By then, you have already used the same borrowing rules to update a sensor registry.

In the first labs, you get a function signature, a few concrete inputs and a test you can run immediately. Later, you decide which operations belong in the public API and what a caller can safely assume after a failure. The worked solutions explain how to check those decisions.

Some programs deliberately fail to compile. Before applying a suggested fix, identify the line that created the constraint and the line that broke it. That habit also helps when reviewing AI-generated Rust that adds a clone to make a diagnostic disappear.

### A sample exercise

In [lesson 1.3](https://apajon.github.io/rust-for-python-developers/en/lessons/1.3.html), you implement the distance between two points. The starter project supplies this function in `src/lib.rs`:

```rust
pub fn distance_2d(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    todo!()
}
```

The distance from (1, 2) to (4, 6) should be 5. Two identical points should give 0. From the root of the extracted [starter kit](https://apajon.github.io/rust-for-python-developers/Rust-M10-Exercises.zip), run:

```sh
cd 1.3
cargo check --tests
cargo test --test validation distance -- --exact
```

The starter compiles. The test fails when it reaches `todo!()`. Implement `square`, `norm_2d` and `distance_2d`, then rerun the same test.

## Capstone project · OrbitLab

A satellite reports once per second whether it is in shadow. A monitoring application needs every observation to confirm that the sensor is still reporting. An eclipse counter only needs to know when the satellite enters shadow. Counting every positive reading would count a single eclipse many times.

OrbitLab lets both clients use the same stream of simulated observations. The project separates three responsibilities:

- **Rust core** stores the current value, tracks revisions and timestamps, and records transitions.
- **Python extension** exposes the tracker, translates errors and manages callbacks.
- **Python reference** provides an independent implementation for comparing behavior.

### Using the completed extension

After building the native package in [lesson 9.2](https://apajon.github.io/rust-for-python-developers/en/lessons/9.2.html), run this example in its Python environment:

```python
from orbitlab_native import EclipseTracker

tracker = EclipseTracker(False)
tracker.on_sample(lambda event: print("Sample", event.in_shadow))
tracker.on_ingress(lambda event: print("Entered shadow"))
tracker.on_egress(lambda event: print("Returned to sunlight"))

for in_shadow in (True, True, False):
    tracker.observe(in_shadow)

print("Revision", tracker.version)
tracker.clear()
```

The three observations produce three sample notifications, one entry and one exit. The final revision is **2** because the repeated observation leaves the state unchanged.

You build a Rust library, package it as an installable Python wheel and run a demonstration script and benchmarks. Rust and Python tests cover error handling, callback behavior and the agreement between both implementations across 62 scenarios.

[Start OrbitLab](https://apajon.github.io/rust-for-python-developers/en/lessons/9.1.html) · [Starter project](https://apajon.github.io/rust-for-python-developers/Rust-M16-Exercises.zip) · [Worked solution](https://apajon.github.io/rust-for-python-developers/Rust-M16-Solutions.zip)

<a id="books"></a>

### Replay a failed notification

After building the extension, run these commands from the OrbitLab directory in the same Python environment.

```sh
python replay.py --fail
python replay.py --native --fail
```

The first command runs the Python reference. The second runs the installed Rust extension. Compare the state just after the error and again after the next reading. Would retrying the first reading deliver the notification that was missed?

## Books and offline access

Extract the ZIP for your language and open `index.html`. Both volumes, the starter projects and the runnable solutions are included. Work in `exercises/` and keep `solutions/` for review.

The links below follow the current course. Find earlier editions on [GitHub Releases](https://github.com/apajon/rust-for-python-developers/releases) with matching projects and SHA-256 checksums.

| Language | Course | Solutions | Both volumes |
|---|---|---|---|
| [English](https://apajon.github.io/rust-for-python-developers/en/) | [PDF](https://apajon.github.io/rust-for-python-developers/en/Course.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/en/Course.html) | [PDF](https://apajon.github.io/rust-for-python-developers/en/Solutions.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/en/Solutions.html) | [Download ZIP](https://apajon.github.io/rust-for-python-developers/en/books.zip) |
| [French](https://apajon.github.io/rust-for-python-developers/fr/) | [PDF](https://apajon.github.io/rust-for-python-developers/fr/Cours.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/fr/Cours.html) | [PDF](https://apajon.github.io/rust-for-python-developers/fr/Corriges.pdf) · [HTML](https://apajon.github.io/rust-for-python-developers/fr/Corriges.html) | [Download ZIP](https://apajon.github.io/rust-for-python-developers/fr/livres.zip) |

Reading works offline. Install the toolchain and fetch dependencies before working without a network connection. For printing, use US Letter at actual size, double-sided with long-edge binding. Start each volume on a separate sheet.

## Exercise downloads

Download a pair of ZIPs to work through individual modules. Extract each into its own directory to keep your work separate from the solutions.

| Modules | Content | Starter projects | Worked solutions |
|---|---|---|---|
| 0 and 1 | Environment and fundamentals | [Exercises](https://apajon.github.io/rust-for-python-developers/Rust-M10-Exercises.zip) | [Solutions](https://apajon.github.io/rust-for-python-developers/Rust-M10-Solutions.zip) |
| 2 | Data structures | [Exercises](https://apajon.github.io/rust-for-python-developers/Rust-M11-Exercises.zip) | [Solutions](https://apajon.github.io/rust-for-python-developers/Rust-M11-Solutions.zip) |
| 3 | Ownership and borrowing | [Exercises](https://apajon.github.io/rust-for-python-developers/Rust-M12-Exercises.zip) | [Solutions](https://apajon.github.io/rust-for-python-developers/Rust-M12-Solutions.zip) |
| 4 and 5 | Abstraction and errors | [Exercises](https://apajon.github.io/rust-for-python-developers/Rust-M13-Exercises.zip) | [Solutions](https://apajon.github.io/rust-for-python-developers/Rust-M13-Solutions.zip) |
| 6 and 7 | Libraries and callbacks | [Exercises](https://apajon.github.io/rust-for-python-developers/Rust-M14-Exercises.zip) | [Solutions](https://apajon.github.io/rust-for-python-developers/Rust-M14-Solutions.zip) |
| 8 | Python integration | [Exercises](https://apajon.github.io/rust-for-python-developers/Rust-M15-Exercises.zip) | [Solutions](https://apajon.github.io/rust-for-python-developers/Rust-M15-Solutions.zip) |
| 9 | OrbitLab | [Exercises](https://apajon.github.io/rust-for-python-developers/Rust-M16-Exercises.zip) | [Solutions](https://apajon.github.io/rust-for-python-developers/Rust-M16-Solutions.zip) |

The [additional ownership kit](https://apajon.github.io/rust-for-python-developers/Rust-M8-Labs.zip) includes 63 standalone Rust programs. Nineteen deliberately fail to compile. Open `M3/index.html` and predict each diagnostic before checking the answer.

## Contributing and translations

Corrections, exercise improvements and technical reviews are welcome. To [report a problem](https://github.com/apajon/rust-for-python-developers/issues/new), include the lesson number, language and the first point where the instructions became unclear.

The course is available in English and French. To contribute another language, start with a pull request for one lesson.

[Contribution guidelines](CONTRIBUTING.md) · [Teaching manifesto](docs/Teaching-manifesto.md) · [Translation guidelines](TRANSLATING.md) · [Changelog](CHANGELOG.md)

## License

- Course material and illustrations are licensed under [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt).
- Code examples and software are licensed under [MIT](LICENSES/MIT.txt).

See [licensing and attribution](LICENSE.md) for details.

## Support the course

If you use the course and would like to support its continued development, you can contribute through Buy Me a Coffee.

[![Buy Me a Coffee](https://img.shields.io/badge/Buy_Me_a_Coffee-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=161616)](https://buymeacoffee.com/adrienpajon)
