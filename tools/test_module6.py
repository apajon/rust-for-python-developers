"""Replay the four connected experiments in a real Cargo project."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

examples = Path(__file__).resolve().parents[1] / "examples/M6"


def snippet(key):
    return (examples / f"l6.{key}").read_text()


def cargo(command, expected="", error=False):
    result = run(["cargo", *command.split()], cwd=root, capture_output=True, text=True)
    log = result.stdout + result.stderr
    assert bool(result.returncode) == error and expected in log, log


with TemporaryDirectory() as tmp:
    root = Path(tmp)
    cargo("new --lib state_core --edition 2024 --vcs none")
    root /= "state_core"
    lib = root / "src/lib.rs"
    lib.write_text(snippet("1-2.rs"))
    cargo("check", "E0583", True)
    counter = root / "src/counting.rs"
    counter.write_text(snippet("1-3.rs"))
    client = root / "examples/read.rs"
    client.parent.mkdir()
    client.write_text(snippet("1-4.rs"))
    cargo("run --example read", "1\n")
    client.write_text(snippet("1-4.rs").replace("n.value()", "n.value"))
    cargo("check --lib")
    cargo("check --example read", "E0616", True)
    client.write_text(snippet("1-4.rs"))
    counter.with_suffix("").mkdir()
    counter.rename(root / "src/counting/mod.rs")
    cargo("run --example read", "1\n")
    lib.write_text(lib.read_text() + "\npub type Data = std::collections::HashMap<u32, f64>;\n"
                   + snippet("2-1.rs") + snippet("2-3.rs"))
    (root / "tests").mkdir()
    (root / "tests/geometry.rs").write_text(snippet("2-2.rs"))
    cargo("test --lib", "tests::empty")
    cargo("test --test geometry", "right_angle")
    cargo("test --doc", "1 passed")
    lib.write_text(lib.read_text().replace("fn double", "fn twice"))
    cargo("check --lib")
    cargo("test --doc", "E0425", True)
    lib.write_text(lib.read_text().replace("::double", "::twice"))
    manifest = root / "Cargo.toml"
    base = manifest.read_text()
    manifest.write_text(base + "\n" + snippet("3-1.toml"))
    cargo("check --features diagnostics")
    cargo("check --features trace", "trace", True)
    manifest.write_text(base + "\n" + snippet("3-2.toml"))
    lib.write_text(lib.read_text() + snippet("3-3.rs") + snippet("3-5.rs"))
    cargo("test --no-default-features", "without_trace")
    cargo("test --features trace", "with_trace")
    cargo("test --features diagnostics", "with_trace")
    clean = lib.read_text()
    lib.write_text(clean.replace('assert!(!cfg!(feature = "trace"));',
                                 'if cfg!(feature = "trace") { let _ = describe(7); }'))
    cargo("test --lib --features trace")
    cargo("test --lib --no-default-features", "E0425", True)
    lib.write_text(clean)
    review = root / "examples/review.rs"
    review.write_text(snippet("4-2.rs") + snippet("4-4.rs"))
    cargo("run --example review", "0.0 -> 0.0")
    review.write_text(review.read_text().replace(".unwrap_or_default()", ""))
    cargo("check --example review", "E0308", True)
    review.write_text(review.read_text().replace("-> f64", "-> Option<f64>"))
    cargo("run --example review", "None -> Some(0.0)")
    print("Module 6 experiments passed")
