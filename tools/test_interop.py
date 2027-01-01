"""Test both downloaded M15 kits in isolated CPython environments."""
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
CODES = ("E0308", "E0308", "E0277", "E0594", "E0277", "E0382", "E0373", "E0603")


OBSERVATIONS = {
    "8.1": ["registered True", "result 7"],
    "8.2": ["5.0", "TypeError"],
    "8.3": ["[1.0, 2.0] [-2.0, -4.0] False", "2 3", "2 3", "1 4"],
    "8.4": ["True False", "1.0 3.0 3.0 0.0"],
    "8.5": ["TypeError 2.0", "ValueError 2.0", "accepted -4.0"],
    "8.6": ["energy_attached", "extract", "25.0", "energy", "extract", "25.0"],
    "8.7": ["before True", "received 7", "during True", "after False"],
    "8.8": ["0.8.8", "0.0 [1, 1, 0]"],
}


def check(folder, kit, work):
    env = os.environ.copy()
    env.pop("VIRTUAL_ENV", None)
    env.pop("PYTHONPATH", None)
    env["CARGO_TARGET_DIR"] = str(work / "target")
    env["PYO3_PYTHON"] = sys.executable
    env["UV_LINK_MODE"] = "copy"
    py = folder / ".venv/bin/python"

    def run(*cmd, cwd=folder, failure=None):
        p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True,
                           text=True, timeout=600)
        log = p.stdout + p.stderr
        if failure:
            assert p.returncode and failure in log, (cmd, log)
        elif p.returncode:
            raise RuntimeError((cmd, log))
        return log

    print(kit, folder.name, flush=True)
    run("rustc", "--edition=2024", "--emit=metadata", "diagnostics/experiment.rs",
        failure=CODES[int(folder.name[-1])-1])
    for lang in ("fr", "en"):
        path = ROOT / "content" / lang / "solutions/M8" / (folder.name + ".md")
        assert CODES[int(folder.name[-1])-1] in path.read_text(), path
    run("uv", "sync", "--locked", "--no-install-project", "--python", sys.executable)
    env["VIRTUAL_ENV"] = str(py.parent.parent)
    env["PATH"] = str(py.parent) + os.pathsep + env["PATH"]
    run("cargo", "check", "--locked", "--all-targets", "--all-features")
    failure = "not yet implemented" if kit == "Exercises" else None
    for flags in ([], ["--release"]):
        log = run("cargo", "test", "--locked", "--test", "validation", *flags, failure=failure)
        if failure:
            assert log.count(failure) == (folder / "tests/validation.rs").read_text().count("#[test]"), log
    run("maturin", "develop", "--locked")
    run(py, "-I", "-c", f"import atelier_native as m; assert m.LESSON == '{folder.name}'", cwd=work)
    tests = str(folder / "tests/test_api.py")
    log = run(py, "-I", "-m", "pytest", "-q", tests, cwd=work, failure=failure)
    print(log.splitlines()[-1], flush=True)
    if not failure:
        run("cargo", "fmt", "--check")
        run("cargo", "clippy", "--locked", "--all-targets", "--all-features", "--", "-D", "warnings")
        wheels = folder / "dist"
        run("maturin", "build", "--locked", "--release", "-i", py, "--out", wheels)
        wheel, = wheels.glob("*.whl")
        clean = folder / ".verify"
        exe = clean / "bin/python"
        run("uv", "venv", "--python", sys.executable, clean)
        run("uv", "pip", "install", "--python", exe, "--no-deps", wheel)
        run(exe, "-I", "-c", "import atelier_native as m,sys; from pathlib import Path; "
            "assert Path(m.__file__).is_relative_to(sys.prefix); "
            f"assert m.LESSON == '{folder.name}'", cwd=work)
        run("uv", "pip", "install", "--python", exe, "pytest>=8,<10")
        run(exe, "-I", "-m", "pytest", "-q", tests, cwd=work)
        for interpreter in (py, exe):
            lines = run(interpreter, "-I", folder / "observe.py", cwd=work).splitlines()
            assert (lines[3:] if folder.name == "8.1" else lines) == OBSERVATIONS[folder.name], lines
        print(folder.name, "development and wheel probes passed", flush=True)
        if (folder / "bench.py").exists():
            run(exe, "-I", folder / "bench.py", cwd=work)


if __name__ == "__main__":
    for kit in ("Solutions", "Exercises"):
        with TemporaryDirectory() as tmp:
            work = Path(tmp)
            with ZipFile(ROOT / f"_site/Rust-M15-{kit}.zip") as z:
                z.extractall(work)
            for i in range(1, 9):
                check(work / f"8.{i}", kit, work)
