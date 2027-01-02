# Changelog

## v1.0.0-rc.2 (release candidate)

The English and French editions now cover 56 lessons in 10 modules. Readers can follow a measurement from a Rust registry into a Python callback and compare the result with a pure Python implementation.

### Learning path

- Work from a first Cargo build to the planar robot exercise with the units, equations and numerical checks supplied.
- Explore ownership through 63 standalone experiments, including 19 deliberate compilation failures.
- Trace how errors, subscriptions and state changes interact across modules. Each of the eight Python integration labs includes an observation script.
- Replay a failing OrbitLab callback against both implementations and explain which notifications are lost.

### Books and checks

- Use 52 numbered projects and one shared two-part capstone with separate starting points and worked solutions.
- Check expected compiler diagnostics against both language editions. Verify the exercises bundled with the books and the behavior of installed wheels.

See the [RC2 reading and review guide](docs/RELEASE-v1.0.0-rc.2.md). The [course audit](docs/Audit-M30.md) records the scope and limits of the checks.

## v1.0.0-rc.1 (release candidate)

The first release candidate covers 54 lessons in English and French, from the first Cargo project to a tested native Python wheel. The language editions share code examples and keep answers in a separate volume.

### Learning path

- Predict a result before moving on in every lesson. Check the explanation in the matching solution.
- Create sibling packages for the build profile experiment and use a disposable library for deliberate formatting and unit test failures.
- Introduce text views, slices, shared test logs and interior mutability at their first practical use.
- Practice with 52 numbered projects and a single two-part OrbitLab capstone. Use 47 additional ownership experiments to investigate compiler behavior.

### Distribution

- Open index.html inside either extracted book archive. Both volumes, starter projects, worked projects, the planar robot and the extra ownership kit are included.
- Verify the first build, local download targets, exercise filters and offline archive contents during CI. CI validates the four print PDFs.
- [Release automation](docs/Releasing.md) builds versioned books, standalone kits and SHA-256 checksums. A manual preview can be checked before publishing.

See [candidate notes](docs/RELEASE-v1.0.0-rc.1.md) and the [audit](docs/Audit-M17.md) for test coverage and limits.
