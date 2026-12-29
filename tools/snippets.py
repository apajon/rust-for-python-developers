"""Resolve numbered examples once for both the web and book renderers."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LANG = {".txt": "text", ".rs": "rust", ".py": "python", ".sh": "sh", ".toml": "toml"}
MARK = re.compile(r"^\{\{example ([ls]\d+\.\d+-\d+)\}\}$", re.MULTILINE)
FILES = {}
for path in sorted((ROOT / "examples").glob("M*/*")):
    if path.suffix not in LANG:
        continue
    if path.stem in FILES:
        raise ValueError(f"Duplicate ID {path.stem}")
    FILES[path.stem] = path


def code(key):
    return FILES[key].read_text(encoding="utf-8").rstrip("\n")


LAB_BASE = "https://apajon.github.io/rust-for-python-developers/"
LAB_KITS = {"0": "M10", "1": "M10", "2": "M11", "3": "M12", "4": "M13", "5": "M13", "6": "M14", "7": "M14", "8": "M15", "9": "M16"}


NO_KIT = {"0.0", "0.5"}


def lab_url(n):
    return LAB_BASE + f"Rust-{LAB_KITS[n[0]]}-Exercises.zip"


def lab_files(d):
    files = [d / "Cargo.toml", d / "Cargo.lock"]
    for folder in ("src", "tests", "diagnostics", "examples"):
        files.extend(sorted((d / folder).rglob("*.rs")))
    if (d / "pyproject.toml").is_file():
        files.extend([d / "pyproject.toml", d / "uv.lock", d / "tests/test_api.py"])
        files.extend(sorted(d.glob("*.py")))
    if (d / "audit.sh").is_file():
        files.append(d / "audit.sh")
    return files


def lab_source(d, path, solution):
    if solution:
        answers = d.parent.parent / "answers"
        override = answers / d.name / path.relative_to(d)
        if override.exists():
            return override
        if path == d / "src/lib.rs" and (answers / (d.name + ".rs")).exists():
            return answers / (d.name + ".rs")
    return path


def expand(text):
    text = re.sub(r"^\{\{download (\d+\.\d+)\}\}$", lambda m: lab_url(m[1]), text, flags=re.M)
    def project(match):
        key, n = match.groups()
        d = ROOT / "exercises" / n
        if key == "pytest":
            code = (d / "tests/test_api.py").read_text().rstrip()
            return f"~~~python\n{code}\n~~~"
        if key != "validation" and (ROOT / "answers" / n).is_dir():
            blocks = []
            for f in sorted((d / "src").glob("*.rs"), key=lambda p: (p.name != "lib.rs", p.name)):
                src = lab_source(d, f, key == "answer")
                blocks.append(f"~~~rust\n// src/{f.name}\n{src.read_text().rstrip()}\n~~~")
            return "\n\n".join(blocks)
        path = {
            "starter": ROOT / "exercises" / n / "src/lib.rs",
            "validation": ROOT / "exercises" / n / "tests/validation.rs",
            "answer": ROOT / "answers" / (n + ".rs"),
        }[key]
        return f"~~~rust\n{path.read_text().rstrip()}\n~~~"

    text = re.sub(r"^\{\{(starter|validation|answer|pytest) ([0-8]\.\d)\}\}$",
                  project, text, flags=re.M)
    def insert(match):
        key = match[1]
        return f"~~~{LANG[FILES[key].suffix]}\n{code(key)}\n~~~"

    result = MARK.sub(insert, text)
    if "{{example" in result:
        raise ValueError("Malformed example reference")
    return result
