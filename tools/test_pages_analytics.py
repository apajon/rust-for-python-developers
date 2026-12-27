"""Exercise deployment on a temporary copy. No external requests."""
import shutil
import tempfile
from pathlib import Path
from pages_analytics import inject, BEACON

with tempfile.TemporaryDirectory() as directory:
    root = Path(directory) / "site"
    shutil.copytree("_site", root)
    reader = {root / "index.html"}
    for lang in ("en", "fr"):
        reader.add(root / lang / "index.html")
        for kind in ("lessons", "solutions"):
            reader.update((root / lang / kind).glob("*.html"))
    assert all(BEACON not in p.read_text() for p in root.rglob("*.html"))
    assert inject(root, "") == 0
    try:
        inject(root, 'bad"></script>')
    except ValueError:
        pass
    else:
        raise AssertionError("Unsafe value accepted")
    assert inject(root, "a"*32) == len(reader)
    assert inject(root, "a"*32) == 0
    for p in root.rglob("*"):
        if p in reader:
            assert p.read_text().count(BEACON) == 1
        elif p.is_file():
            assert p.read_bytes() == (Path("_site") / p.relative_to(root)).read_bytes()
    print(len(reader), "reader pages verified, offline files unchanged")
