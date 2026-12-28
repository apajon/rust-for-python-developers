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
LAB_KITS = {"0": "M10", "1": "M10", "2": "M11", "3": "M12", "4": "M13", "5": "M13"}


def lab_url(n):
    return LAB_BASE + f"Rust-{LAB_KITS[n[0]]}-Exercises.zip"


def expand(text):
    text = re.sub(r"^\{\{download (\d+\.\d+)\}\}$", lambda m: lab_url(m[1]), text, flags=re.M)
    def project(match):
        key, n = match.groups()
        path = {
            "starter": ROOT / "exercises" / n / "src/lib.rs",
            "validation": ROOT / "exercises" / n / "tests/validation.rs",
            "answer": ROOT / "answers" / (n + ".rs"),
        }[key]
        return f"~~~rust\n{path.read_text().rstrip()}\n~~~"

    text = re.sub(r"^\{\{(starter|validation|answer) ([0-5]\.\d)\}\}$",
                  project, text, flags=re.M)
    def insert(match):
        key = match[1]
        return f"~~~{LANG[FILES[key].suffix]}\n{code(key)}\n~~~"

    result = MARK.sub(insert, text)
    if "{{example" in result:
        raise ValueError("Malformed example reference")
    return result
