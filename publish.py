"""Generate the public site from the curriculum and the available lesson pairs."""
import re
import shutil
import tomllib
from html import escape
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from tools import book

config = tomllib.loads(Path("curriculum/lessons.toml").read_text())
ids = config["lessons"]
languages = config["languages"]
out = Path("_site")
labels = {
    "fr": ("Cours", "Corrigé", "Accueil", "Rust pour développeurs Python"),
    "en": ("Lesson", "Solution", "Home", "Rust for Python Developers"),
}
kinds = ("lessons", "solutions")
if len(set(ids)) != len(ids):
    raise ValueError("Duplicate lesson ID")
texts = {}
for lang in languages:
    base = Path("content") / lang
    for kind in kinds:
        for path in (base / kind).glob("M*/*.md"):
            n = path.stem
            if n not in ids or path.parent.name != "M"+n.split(".")[0]:
                raise ValueError(path)
            body = path.read_text().strip()
            if not body or (kind == "lessons" and not body.startswith("# ")):
                raise ValueError(path)
            texts[lang, n, kind] = body
    for n in ids:
        found = sum((lang, n, kind) in texts for kind in kinds)
        if found == 1 or (not found and lang == config["source"]):
            raise ValueError(f"Incomplete pair: {lang}/{n}")

for corr in (False, True):
    book.render(corr)
out.mkdir(exist_ok=True)
for lang in languages:
    directory = out / lang
    directory.mkdir(exist_ok=True)
    visible = [n for n in ids if (lang,n,"lessons") in texts]
    titles = {n: escape(texts[lang,n,"lessons"].splitlines()[0][2:]) for n in visible}
    modules = (Path("content") / lang / "modules.txt").read_text().splitlines()
    items = []
    for i, title in enumerate(modules):
        links = [f'<a href="lessons/{n}.html"><b>{n}</b> {titles[n]}</a>'
                 for n in visible if n.startswith(f"{i}.")]
        if links:
            items.append(f'<details open><summary>{i:02} · {escape(title)}</summary>{"".join(links)}</details>')
    home = (Path("templates") / f"{lang}.html").read_text()
    home = home.replace("{{css}}",book.css).replace("{{modules}}","".join(items))
    home = home.replace("{{nombre}}",str(len(visible))).replace("Cours.html#l0.1","lessons/0.1.html")
    (directory / "index.html").write_text(home)
    for k, kind in enumerate(kinds):
        dest = directory / kind
        dest.mkdir(exist_ok=True)
        for pos,n in enumerate(visible):
            nav = [f'<a href="../index.html">{labels[lang][2]}</a>']
            for alt in languages:
                if alt != lang and (alt,n,kind) in texts:
                    nav.append(f'<a hreflang="{alt}" href="../../{alt}/{kind}/{n}.html">{alt.upper()}</a>')
            pairs = [f'<a href="../{kinds[1-k]}/{n}.html">{labels[lang][1-k]} {n}</a>']
            if pos:
                pairs.insert(0,f'<a href="{visible[pos-1]}.html">← {visible[pos-1]}</a>')
            if pos+1<len(visible):
                pairs.append(f'<a href="{visible[pos+1]}.html">{visible[pos+1]} →</a>')
            blocks = book.parse(texts[lang,n,kind])
            tags = {"head":"h3", "body":"p", "code":"pre"}
            body = "".join(f"<{tags[t]}>{escape(v)}</{tags[t]}>" for t,v in blocks)
            page = f"""<!doctype html><html lang="{lang}"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{titles[n]} | {labels[lang][k]} {n} | {labels[lang][3]}</title>
<style>{book.css}footer{{font-size:18px}}header{{padding:1em 0}}</style>
<header>{" · ".join(nav)}</header><main><small>{labels[lang][k]} {n}</small>
<h1>{titles[n]}</h1>{body}</main><footer>{" · ".join(pairs)}</footer></html>"""
            (dest/f"{n}.html").write_text(page)
    print(lang,len(visible),"lesson pairs")

fr = out / "fr"
with ZipFile(fr/"livres.zip","w",ZIP_DEFLATED) as z:
    for name in ("Cours","Corriges"):
        for ext in ("html","pdf"):
            f = Path("editions")/f"Rust-V2-{name}.{ext}"
            z.write(f,f.name)
            shutil.copyfile(f,fr/f"{name}.{ext}")
(out/"index.html").write_text(f"""<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Rust for Python Developers · Rust pour développeurs Python</title>
<style>{book.css}</style><header><small>RUST 2024 / PYTHON 3.12 / PyO3</small>
<h1>Rust for Python Developers</h1>
<p>From a two-link robotic arm to a native Python extension.</p>
<h2><a href="en/index.html">English preview →</a></h2>
<p>Try lesson 2.1 on structs and data modelling.</p></header>
<section lang="fr"><h2><a href="fr/index.html">Rust pour développeurs Python →</a></h2>
<p>Cours complet en français · {len(ids)} leçons, exercices, corrigés et livres PDF.</p></section></html>""")
for f in out.rglob("*.html"):
    for href in re.findall(r'href="([^"]+)"',f.read_text()):
        path, _, anchor = href.partition("#")
        target = f.parent / path if path else f
        if not target.is_file() or (anchor and f'id="{anchor}"' not in target.read_text()):
            raise ValueError(f"{f}: {href}")
