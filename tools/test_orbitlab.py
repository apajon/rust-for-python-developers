"""Validate the two public OrbitLab downloads and the offline copies."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from zipfile import ZipFile

site = Path(__file__).resolve().parents[1] / "_site"
env = os.environ.copy()
for key in ("REFERENCE_ONLY", "PYTHONPATH", "VIRTUAL_ENV", "PYTHONOPTIMIZE"):
    env.pop(key, None)


def run(*cmd, expected=None, reference=False):
    process = subprocess.run(cmd, cwd=lab, text=True, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT,
                             env=env | ({"REFERENCE_ONLY": "1"} if reference else {}))
    if expected:
        assert process.returncode and expected in process.stdout, process.stdout
    elif process.returncode:
        raise RuntimeError(process.stdout)
    return process.stdout


with tempfile.TemporaryDirectory() as tmp:
    for kit in ("Exercises", "Solutions"):
        start = kit == "Exercises"
        lab = Path(tmp) / kit / "orbitlab"
        archive = f"Rust-M16-{kit}.zip"
        with ZipFile(site / archive) as z:
            z.extractall(lab.parent)
            for lang, name in (("en", "books"), ("fr", "livres")):
                kind = "lessons" if start else "solutions"
                for n in ("9.1", "9.2"):
                    html = (site / lang / kind / (n + ".html")).read_text()
                    assert f'href="../../{archive}"' in html
                if start:
                    with ZipFile(site / lang / (name + ".zip")) as offline:
                        for f in z.namelist():
                            if f.startswith("orbitlab/"):
                                assert z.read(f) == offline.read("exercises/" + f)
        tests = ("-m", "unittest", "discover", "-s", "tests")
        run(sys.executable, *tests, "-p", "test_contract.py", reference=True)
        run(sys.executable, *tests, "-p", "test_prediction.py", reference=True,
            expected="AssertionError" if start else None)
        core = ("--manifest-path", "core/Cargo.toml")
        native = ("--manifest-path", "native/Cargo.toml")
        for flags in ([], ["--release"]):
            run("cargo", "test", "--locked", *core, *flags,
                expected="not yet implemented" if start else None)
        run("cargo", "check", "--locked", *native)
        if start:
            continue
        for package in (core, native):
            run("cargo", "fmt", *package, "--check")
            run("cargo", "clippy", "--locked", *package, "--", "-D", "warnings")
        run("maturin", "build", "--locked", "--release", *native,
            "-i", sys.executable, "--out", "dist")
        wheel, = (lab / "dist").glob("*.whl")
        py = lab / ".wheel/bin/python"
        run("uv", "venv", "--python", sys.executable, ".wheel")
        run("uv", "pip", "install", "--python", py, "--no-deps", wheel)
        run(py, "-I", "-c", "import sys, orbitlab_native as m; from pathlib import Path; "
            "assert Path(m.__file__).is_relative_to(sys.prefix)")
        print(run(py, *tests))
        for flags in ([], ["--fail"]):
            expected = run(py, "replay.py", *flags)
            assert expected == run(py, "replay.py", "--native", *flags)
            assert expected.splitlines()[-1] == "first 0 1 1"
            assert ("1 error 1 1" in expected) == bool(flags)
        assert run(py, "demo.py").splitlines()[-1] == "False 2"
        print(run(py, "bench.py"))
