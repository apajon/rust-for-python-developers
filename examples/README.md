# Shared example sources

The same file feeds the website, the PDF and the standalone HTML books in every language. For example, {{example l2.1-1}} resolves to M2/l2.1-1.rs. The first letter is l for a lesson or s for a solution. The final number is a stable identifier within that document. New snippets need a unique identifier, even if they are inserted between existing examples. Use a marker alone on a line. Keep the ID unchanged when editing an example.

The .rs files include deliberately incomplete fragments and compile-fail examples. They are teaching material. Running rustc directly on every file would lose the context of earlier lessons.

## Validation from the repository root

Use Rust stable, a native linker, uv and CPython 3.12 with development headers. These commands target macOS and Linux. The first build needs internet access.

~~~sh
uv venv --python 3.12 .venv
source .venv/bin/activate
uv pip install reportlab==4.4.10 pygments==2.21.0 maturin==1.17.1
python tools/check.py
cargo run --locked --manifest-path projects/robot/Cargo.toml
cargo test --locked --manifest-path projects/smartvalue/core/Cargo.toml
python tools/native.py
python publish.py
~~~

tools/check.py validates references, checks Bash syntax without running the commands, parses TOML, checks Python syntax and compiles non-PyO3 fragments in temporary harnesses. CONTEXT supplies earlier definitions. CHECKS adds selected behavioral assertions. FAIL declares required diagnostic codes. The one_meter test in l0.4-2 must compile and fail at runtime. Expected errors must match the declared code, so a syntax error cannot accidentally pass a borrowing exercise.

tools/native.py combines the incremental module 8 snippets into a training extension, builds it alongside SmartValue, installs both wheels in a disposable environment, runs the shared contract tests and executes the Python examples. Some snippets only define types or functions. A successful build alone does not establish mathematical correctness. Inline code in prose and text-only illustrations are outside this check.

When changing a fragment's dependencies, adjust its harness too. Use short code lines for print. Do not edit generated files in _site/ or editions/.
