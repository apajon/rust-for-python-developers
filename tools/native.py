"""Build both wheels and test installed packages in a disposable virtualenv."""

import os
import subprocess as sp
import sys
import tempfile
from pathlib import Path

from snippets import FILES, ROOT, code


def atelier():
    used = set()

    def get(key):
        used.add(key)
        return code(key)

    start = get("l8.2-3")
    answer = get("s8.2-1")
    meter = get("l8.4-1")
    reset = get("l8.4-3")
    raw = meter.rstrip()[:-1] + "\n" + get("s8.4-1") + "\n" + reset + "\n}"
    checked = (
        meter.split("#[new]")[0]
        + get("s8.5-1")
        + "\n"
        + reset
        + "\n"
        + "#[getter]"
        + meter.split("#[getter]")[1]
    )
    units = [
        "mod initial {\n"
        + raw.replace("#[pyclass]", "use pyo3::prelude::*;\n#[pyclass]")
        + "\n}",
        "mod first {\n"
        + start.replace("fn atelier_native(", "fn first_stage(")
        + "\n}",
        start.split("#[pymodule]")[0],
        "#[pyfunction]" + answer.split("#[pyfunction]")[1].split("#[pymodule]")[0],
        checked,
    ]
    for key in [
        "l8.3-1",
        "l8.3-2",
        "l8.5-1",
        "l8.5-2",
        "l8.6-1",
        "l8.6-2",
        "l8.7-1",
        "l8.7-3",
        "s8.3-1",
        "s8.6-2",
        "s8.7-1",
    ]:
        units.append(get(key))
    units.append("""
#[pyfunction]
fn fail_for_test(missing: bool) -> PyResult<()> {
    Err(translate(if missing { DeviceError::Missing(12) } else { DeviceError::BadGain }))
}
#[pyfunction]
fn has_handler(py: Python<'_>, s: Py<Signal>) -> PyResult<bool> {
    Ok(snapshot(&s, py)?.is_some())
}
""")
    registrations = ["m.add_class::<Meter>()?;", "m.add_class::<Signal>()?;"]
    for name in [
        "fail_for_test",
        "has_handler",
        "ping",
        "byte_count",
        "total",
        "scale",
        "energy",
        "attached",
        "energy_attached",
        "notify",
    ]:
        registrations.append(f"m.add_function(wrap_pyfunction!({name}, m)?)?;")
    units.append(
        "#[pymodule]"
        + answer.split("#[pymodule]")[1].replace(
            "Ok(())", "\n".join(registrations) + "\nOk(())"
        )
    )
    assert used == {k for k, p in FILES.items() if k[1:3] == "8." and p.suffix == ".rs"}
    return "\n".join(units)


def run(*cmd, cwd=ROOT):
    sp.run(cmd, cwd=cwd, check=True, timeout=600)


def validate(work):
    src = work / "atelier"
    (src / "src").mkdir(parents=True)
    (src / "src/lib.rs").write_text(atelier())
    (src / "Cargo.toml").write_text(code("l8.2-1"))
    (src / "pyproject.toml").write_text(code("l8.2-2"))
    orbit = ROOT / "projects/orbitlab"
    wheels = work / "target/wheels"
    for folder in (orbit / "native", src):
        run(
            "maturin",
            "build",
            "--release",
            "-i",
            sys.executable,
            "--out",
            wheels,
            cwd=folder,
        )
    env = work / "venv"
    run("uv", "venv", "--python", sys.executable, env)
    python = env / "bin/python"
    run("uv", "pip", "install", "--python", python, "pytest", *wheels.glob("*.whl"))
    os.environ.pop("REFERENCE_ONLY", None)
    run(python, "-m", "unittest", "discover", "-s", "tests", cwd=orbit)
    run(python, "demo.py", cwd=orbit)
    extra = {
        "l8.5-3": "test_rejected_update()",
        "s8.8-2": "test_smoke()",
        "l8.7-2": """from atelier_native import Signal
signal=Signal()
signal.on(on_value)
signal.emit(4)
signal.emit(9)
assert events==[4]""",
        "l2.8-2": "assert expected([(1,3.,0),(1,4.,0)],1)==(1,3.,0)",
        "l9.1-1": "assert not v.in_shadow() and v.version==2",
        "l9.1-2": "from orbitlab_native import EclipseTracker\nassert exercise(EclipseTracker)[:2]==(False,2)",
        "l9.2-2": "assert len(list(sequences(4)))==31",
        "l8.4-2": "b.reset()\nassert a.value==0.0 and before==1.0",
    }
    for key, path in FILES.items():
        if path.suffix == ".py":
            run(python, "-I", "-c", code(key) + "\n" + extra.get(key, ""), cwd=work)
    run(
        python,
        "-I",
        "-c",
        """import atelier_native as m
assert m.ping()==7 and m.total([2.,3.])==5.
log=[]
m.notify(log.append, 4)
assert log==[4]
import pytest
with pytest.raises(KeyError) as err: m.fail_for_test(True)
assert err.value.args == (12,)
with pytest.raises(ValueError): m.fail_for_test(False)
s=m.Signal()
assert not m.has_handler(s)
s.on(log.append)
assert m.has_handler(s)""",
        cwd=work,
    )


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        validate(Path(temp))
