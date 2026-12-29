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

    shell(snippet("2-1"))
    project = Path(home)/"rust_training/hello_rust"
    program = project/"src/main.rs"

    def run_here(cmd, fails=False):
        p = subprocess.run(["bash", "-ec", cmd], cwd=project, env=env,
                           capture_output=True, text=True)
        assert bool(p.returncode) == fails, (cmd, p.stdout, p.stderr)
        return p.stdout + p.stderr

    here = "cd ~/rust_training/hello_rust\n"
    hello = ["Hello, world!"] * 2
    assert shell(here + snippet("2-5")).splitlines() == hello
    original = (src/"s0.2-1.rs").read_text()
    program.write_text(original)
    banner = (src/"l0.2-7.txt").read_text().splitlines()
    assert shell(here + snippet("2-6")).splitlines() == hello + banner * 2
    shell(snippet("3-1"))
    edited = original.replace("Operational", "Debug experiment")
    program.write_text(edited)
    output = shell(here + snippet("3-2")).splitlines()
    old, new = "Status: Operational", "Status: Debug experiment"
    assert [x for x in output if x.startswith("Status:")] == [new, new, old, new, new]
    shell(here + snippet("3-3"))
    assert "0 passed" in shell(snippet("4-4"))
    tests = "".join("\n" + (src/key).read_text() for key in ("l0.4-1.rs", "s0.4-1.rs"))
    program.write_text(edited + tests)
    assert "2 passed" in run_here("cargo test")
    program.write_text(edited + tests.replace("2 + 2, 4", "2 + 2, 5"))
    assert "addition ... FAILED" in run_here("cargo test", True)
    assert "1 passed" in run_here("cargo test multiplication")
    program.write_text((src/"l0.4-5.txt").read_text() + tests)
    for i, cmd in enumerate(snippet("4-6").splitlines()):
        run_here(cmd, i == 1)
    program.write_text(edited.replace('println!("Rust Training");',
                       (src/"l0.4-7.txt").read_text().strip()) + tests)
    assert "print_literal" in run_here(snippet("4-8"))
    program.write_text(edited + tests)
    run_here("cargo fmt")
    run_here(snippet("5-2"))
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
    shell(snippet("4-90"))
    quality = Path(home)/"rust_training/quality_lab/src/lib.rs"
    quality.write_text((src/"l0.4-2.rs").read_text())
    for cmd, fail in zip(snippet("4-3").splitlines(), [False, True, False, True], strict=True):
        p = subprocess.run(cmd.split(), cwd=quality.parents[1], env=env,
                           capture_output=True, text=True)
        assert bool(p.returncode) == fail, (cmd, p.stdout, p.stderr)
        if cmd.startswith("cargo test"):
            assert "one_meter ... FAILED" in p.stdout
    print("M0: formatting and unit failures distinguished")
