"""Test both downloaded M15 kits in isolated CPython environments."""
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
CODES = ("E0308", "E0308", "E0277", "E0594", "E0277", "E0382", "E0373", "E0603")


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
