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
        assert z.testzip() is None
        for d in Path("exercises").glob("*.*"):
            n = d.name
            for rel in ("Cargo.toml", "src/lib.rs", "tests/validation.rs"):
                assert z.read(f"exercises/{n}/{rel}") == (d / rel).read_bytes()
            milestone = {"0":"M10", "1":"M10", "2":"M11", "3":"M12", "4":"M13", "5":"M13", "6":"M14", "7":"M14", "8":"M15"}[n[0]]
            kit = f"Rust-{milestone}-Exercises.zip"
            lesson = (base / "lessons" / (n+".html")).read_text()
            assert lesson.index(f'href="../../{kit}"') < lesson.index(f'exercises/{n}')
            with ZipFile(base.parent / kit) as source:
                assert f"{n}/Cargo.toml" in source.namelist()
                for item in source.namelist():
                    if item.startswith(n + "/"):
                        assert z.read("exercises/" + item) == source.read(item)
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
                assert page.count('<section id="l') == len(ids) + 1 + 13 * i
                for n in ids:
                    assert page.count(f'<section id="l{n}"') == 1
                assert ('id="lB.11"' in page) == bool(i)
print("All four books and both offline archives passed")

with ZipFile("_site/Rust-M8-Labs.zip") as z:
    assert z.testzip() is None
    for kit in ("Exercises", "Solutions"):
        with ZipFile(f"_site/Rust-M12-{kit}.zip") as source:
            items = [name for name in source.namelist() if name.startswith("3.")]
            assert sum(name.endswith("/Cargo.toml") for name in items) == 8
            for name in items:
                assert z.read(f"M3/{kit}/{name}") == source.read(name)
    programs = {s for s in z.namelist() if s.endswith("/main.rs")}
    assert len(programs) == len(list(Path("examples/M3").glob("*.rs")))
    for lang in ("fr", "en"):
        lessons, answers = [
            z.read(f"M3/{lang}-{kind}.html").decode()
            for kind in ("lessons", "solutions")
        ]
        assert lessons.count("<section ") == answers.count("<section ") == 8
        for program in programs:
            link = 'href="' + program[3:] + '"'
            assert link in (lessons if program.startswith("M3/l") else answers)
            if program.startswith("M3/s"):
                assert link not in lessons
print("Offline module verified")

for path in Path("_site").rglob("*.html"):
    page = path.read_text()
    if path.stem in {"Course", "Solutions", "Cours", "Corriges"}:
        assert "buymeacoffee" not in page
    else:
        assert page.count('href="https://buymeacoffee.com/adrienpajon"') == 1, path
for path in Path("_site").rglob("*.zip"):
    with ZipFile(path) as archive:
        for item in archive.namelist():
            if item.endswith(".html"):
                assert b"buymeacoffee" not in archive.read(item)
print("Support link restricted to the web reader")
