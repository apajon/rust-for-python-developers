"""Replay the published M0 commands without touching the reader's home."""
import os
from pathlib import Path
import subprocess
import tempfile

src = Path("examples/M0").resolve()
with tempfile.TemporaryDirectory() as home:
    env = dict(os.environ, HOME=home,
               CARGO_HOME=os.getenv("CARGO_HOME", str(Path.home()/".cargo")),
               RUSTUP_HOME=os.getenv("RUSTUP_HOME", str(Path.home()/".rustup")))
    def shell(script):
        return subprocess.check_output(["bash", "-ec", script], env=env,
                                       cwd=home, text=True)
    def snippet(key):
        return (src / f"l0.{key}.sh").read_text()

    assert "Hello, world!" in shell(snippet("2-1"))
    shell(snippet("2-2"))
    probe = Path(home)/"rust_training/sonde/src"
    module, main = probe/"sensor.rs", probe/"main.rs"
    module.write_text((src/"l0.2-3.rs").read_text())
    main.write_text((src/"l0.2-4.rs").read_text())
    run = "cd ~/rust_training/sonde && cargo run -q"
    assert shell(run).strip() == "1250 mm"
    (probe/"lib.rs").write_text("pub mod sensor;\n")
    module.write_text(module.read_text().replace("pub(crate)", "pub"))
    main.write_text(main.read_text().replace("mod sensor;", "").replace(
        "sensor::read_mm", "sonde::sensor::read_mm"))
    assert shell(run).strip() == "1250 mm"
    shell(snippet("3-1"))
    before, after = snippet("3-2").split("# Pause:")
    main.write_text('fn main() { println!("A"); }')
    shell(before)
    main.write_text('fn main() { println!("B"); }')
    result = shell("cd ~/rust_training/sonde\n" + after.split("\n", 1)[1])
    assert result.splitlines() == ["A", "B", "A"], result
    print("M0: two sibling packages, module split and A/B/A profile trace passed")
    shell(snippet("4-90"))
    quality = Path(home)/"rust_training/quality_lab/src/lib.rs"
    quality.write_text((src/"l0.4-1.rs").read_text())
    assert "1 passed" in shell("cd ~/rust_training/quality_lab && cargo test")
    quality.write_text((src/"l0.4-2.rs").read_text())
    for cmd, fail in zip(snippet("4-3").splitlines(), [False, True, False, True], strict=True):
        p = subprocess.run(cmd.split(), cwd=quality.parents[1], env=env,
                           capture_output=True, text=True)
        assert bool(p.returncode) == fail, (cmd, p.stdout, p.stderr)
        if cmd.startswith("cargo test"):
            assert "one_meter ... FAILED" in p.stdout
    print("M0: formatting and unit failures distinguished")
