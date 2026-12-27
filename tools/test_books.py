"""Verify the download contracts after running publish.py."""
from pathlib import Path
import tomllib
from zipfile import ZipFile

ids = tomllib.loads(Path("curriculum/lessons.toml").read_text())["lessons"]
for lang, archive, names in [
    ("en", "books.zip", ("Course", "Solutions")),
    ("fr", "livres.zip", ("Cours", "Corriges")),
]:
    base = Path("_site") / lang
    home = (base / "index.html").read_text()
    assert f'href="{archive}"' in home
    with ZipFile(base / archive) as z:
        assert len(z.namelist()) == 4 and z.testzip() is None
        for i, name in enumerate(names):
            assert f'href="{name}.pdf"' in home
            for ext in ("html", "pdf"):
                data = (base / f"{name}.{ext}").read_bytes()
                assert data == z.read(f"Rust-V2-{name}.{ext}")
                if ext == "pdf":
                    assert data.startswith(b"%PDF-") and data.rstrip().endswith(b"%%EOF")
                    continue
                page = data.decode()
                assert f'<html lang="{lang}">' in page
                assert "{{" + "example " not in page
                assert page.count('<section id="l') == len(ids) + 1 + 11 * i
                for n in ids:
                    assert page.count(f'<section id="l{n}"') == 1
                assert ('id="lB.9"' in page) == bool(i)
print("All four books and both offline archives passed")
