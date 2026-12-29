"""Cross-check generated course routes and offline projects after publish.py."""
import re
import tomllib
from pathlib import Path
from zipfile import ZipFile
from snippets import NO_KIT, LAB_BASE, LAB_KITS, ROOT

site = ROOT / "_site"
ids = tomllib.loads((ROOT / "curriculum/lessons.toml").read_text())["lessons"]
assert len(ids) == len(set(ids)) == 56
for link in re.findall(re.escape(LAB_BASE) + r"[^\s)#\x22]*", (ROOT / "README.md").read_text()):
    path = site / link.removeprefix(LAB_BASE)
    assert (path / "index.html" if path.is_dir() else path).is_file(), link

for lang, archive, volume, q, a in (
    ("fr", "livres", "Cours", "Avant de poursuivre • ", "Vérification • "),
    ("en", "books", "Course", "Before moving on • ", "Checkpoint • "),
):
    root = site / lang
    with ZipFile(root / (archive + ".zip")) as z:
        assert len(z.namelist()) == len(set(z.namelist()))
        assert z.read("M3.zip") == (site/"Rust-M8-Labs.zip").read_bytes()
        assert z.read("solutions/robot/src/main.rs") == (ROOT/"projects/robot/src/main.rs").read_bytes()
        index = z.read("index.html").decode()
        for href in re.findall('href="([^"]+)"', index):
            file, _, anchor = href.partition("#")
            assert file in z.namelist(), href
            if anchor:
                assert f'id="{anchor}"' in z.read(file).decode(), href
        for m in set(LAB_KITS.values()):
            for kind, folder in (("Exercises","exercises"), ("Solutions","solutions")):
                with ZipFile(site / f"Rust-{m}-{kind}.zip") as kit:
                    for name in kit.namelist():
                        assert z.read(folder+"/"+name) == kit.read(name), name
        for n in ids:
            assert f'Rust-V2-{volume}.html#l{n}"' in index
            d = "orbitlab" if n.startswith("9.") else n
            if n not in NO_KIT:
                assert f"exercises/{d}/" in index
            m = LAB_KITS[n[0]]
            for kind, kit, marker in (("lessons","Exercises",q), ("solutions","Solutions",a)):
                reader = (root / kind / (n+".html")).read_text()
                assert (f'href="../../Rust-{m}-{kit}.zip"' in reader) == (n not in NO_KIT), (lang,n)
                assert marker in reader and not re.search(r"\{\{(?:example|starter|validation|download|answer|pytest) ", reader), (lang,n,kind)
            if d != "orbitlab" and n not in NO_KIT:
                validation = z.read(f"exercises/{d}/tests/validation.rs").decode()
                for path in (ROOT / "examples" / ("M"+n[0])).glob(f"l{n}-*.sh"):
                    for test in re.findall(r"--test validation (\w+)", path.read_text()):
                        assert f"fn {test}(" in validation, (path,test)
                for f in z.namelist():
                    if f.startswith(f"solutions/{d}/src/") and f.endswith(".rs"):
                        assert b"todo!(" not in z.read(f), f
print("Release routes, checkpoints, filters and both offline trees passed")
