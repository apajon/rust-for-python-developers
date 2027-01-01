"""Verify the same three accepted writes in five packaged clients."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZipFile

root = Path(__file__).resolve().parents[1]
expected = {
    "6.4": ["Some(0.0) -> Some(0.0)", "[4.0, 4.0, 0.0]"],
    "7.1": ["[1, 1, 0]"],
    "7.2": ["[1, 1, 0] calls=3"],
    "7.3": ["axis v1", "calls=1", "axis v1", "calls=2", "axis v2", "calls=3"],
    "7.4": ["1 v1 Update", "1 v1 Change", "1 v1 Rise", "2 v1 Update",
            "3 v2 Update", "3 v2 Change", "3 v2 Fall", "(false, 3, 2)"],
}
with TemporaryDirectory() as tmp:
    with ZipFile(root / "_site/Rust-M14-Solutions.zip") as archive:
        archive.extractall(tmp)
    for lesson, lines in expected.items():
        result = subprocess.check_output(
            ["cargo", "run", "--offline", "--locked", "--quiet", "--example", "watch"],
            cwd=Path(tmp) / lesson, text=True)
        assert result.splitlines() == lines, (lesson, result)
        print(lesson, "watch passed")
    project = Path(tmp) / "7.4"
    subprocess.run(["cargo", "test", "--example", "monitor", "--locked", "--offline"],
                   cwd=project, check=True)
    trace = subprocess.check_output(
        ["cargo", "run", "--offline", "--locked", "--quiet", "--example", "monitor"],
        cwd=project, text=True).splitlines()
    assert trace == expected["7.4"][:-1] + ["calls=3 (false, 3, 2)"], trace
    print("7.4 monitor passed")
