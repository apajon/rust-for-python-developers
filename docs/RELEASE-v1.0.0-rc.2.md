# Rust for Python Developers · v1.0.0-rc.2

What should happen when a callback fails after a sensor reading has already been accepted? This edition follows that question from a Rust data structure to a Python extension you can install and test.

## Choose a starting point

- **New to Rust?** Start at 0.0. In 1.1, compare the failure you get from an unfinished function with the failure you get when the function returns the wrong temperature.
- **Reviewing ownership?** In 3.6, try shortening the use of a borrowed result, then change the signature instead. Explain which version lets you keep the result longer.
- **Building a Python extension?** Start at 8.1. Each lab uses its own environment. Check the imported module path and lesson number before investigating a surprising result.
- **Returning for the capstone?** Keep one OrbitLab directory for 9.1 and 9.2. Predict the log before reading the reference implementation. Then compare both versions when a handler clears its subscriptions and raises an exception.

## Read this edition offline

On the [releases page](https://github.com/apajon/rust-for-python-developers/releases), choose v1.0.0-rc.2. Download `Rust-v1.0.0-rc.2-Books-EN.zip` or `Rust-v1.0.0-rc.2-Books-FR.zip`. Extract the entire archive and open `index.html`. The two volumes include 56 lessons and their solutions, with 52 numbered projects, a two-part capstone and 63 extra ownership experiments.

Print the course and solutions separately on US Letter paper at actual size, duplex, flipping on the long edge. Include each cover to preserve binding margins.

The [English](https://apajon.github.io/rust-for-python-developers/en/) and [French](https://apajon.github.io/rust-for-python-developers/fr/) web editions follow the main branch and may change after publication.

## What to test

Reading works offline. To build native exercises, prepare stable Rust with edition 2024 support, uv, standard CPython 3.12 and the project dependencies. Build wheels locally for your platform. The release contains sources.

[Report a problem](https://github.com/apajon/rust-for-python-developers/issues/new) with the language, lesson number and first instruction that left you unsure what to do. For build failures include your platform, command, first diagnostic, Rust and Python versions. For print issues include the volume and printed page number.
