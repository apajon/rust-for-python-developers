"""Construit les livres puis le site statique, sans dépendance JS."""
import re
import shutil
import subprocess
import sys
from pathlib import Path
from html import escape
from zipfile import ZipFile, ZIP_DEFLATED

root = Path(__file__).resolve().parent
subprocess.run([sys.executable, root / "build.py"], check=True)
out = root / "_site"
out.mkdir(exist_ok=True)
modules = (root / "modules.txt").read_text().splitlines()
volumes = {"Cours": "Corriges", "Corriges": "Cours"}
for name, other in volumes.items():
    base = f"Rust-V2-{name}"
    shutil.copyfile(root / "editions" / (base + ".pdf"), out / (name + ".pdf"))
    page = (root / "editions" / (base + ".html")).read_text()
    page = page.replace("<header>", f'<a href="index.html">← Accueil</a> · <a href="{name}.pdf">PDF</a><header>')
    label = "Voir le corrigé" if name == "Cours" else "Revenir au cours"
    def link(m):
        return m[1]+f'<a href="{other}.html#l{m[2]}">{label}</a> · '
    page = re.sub(r'(<section id="l([0-9]+[.][0-9]+)">.*?<footer>)', link, page, flags=re.S)
    (out / (name + ".html")).write_text(page)

items = []
lessons = []
for i, title in enumerate(modules):
    paths = sorted((root / "cours" / f"M{i}").glob("*.md"), key=lambda p:int(p.stem.split(".")[1]))
    links = []
    for p in paths:
        n = p.stem
        lessons.append(n)
        title_lesson = escape(p.read_text().splitlines()[0][2:])
        links.append(f'<a href="Cours.html#l{n}"><b>{n}</b>{title_lesson}</a>')
    items.append(f'<details><summary>{i:02} · {escape(title)}</summary>{"".join(links)}</details>')
index = (root / "accueil.html").read_text().replace("{{modules}}", "".join(items)).replace("{{nombre}}",str(len(lessons)))
(out / "index.html").write_text(index)
with ZipFile(out / "livres.zip","w",ZIP_DEFLATED) as z:
    for name in volumes:
        for ext in ("html","pdf"):
            f = root / "editions" / f"Rust-V2-{name}.{ext}"
            z.write(f,f.name)
for f in out.glob("*.html"):
    for href in re.findall(r'href="([^"]+)"',f.read_text()):
        path, _, anchor = href.partition("#")
        target = out / path if path else f
        if not target.is_file() or (anchor and f'id="{anchor}"' not in target.read_text()):
            raise ValueError(f"{f}: {href}")
    if f.stem in volumes:
        assert all(f'{volumes[f.stem]}.html#l{n}"' in f.read_text() for n in lessons)
print(len(lessons), "leçons publiées localement")
