"""Generate the public site from the curriculum and the available lesson pairs."""

import re
import shutil
import tomllib
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from tools import book, web, labs, guided

config = tomllib.loads(Path("curriculum/lessons.toml").read_text())
ids = config["lessons"]
languages = config["languages"]
out = Path("_site")
kinds = ("lessons", "solutions")
if len(set(ids)) != len(ids):
    raise ValueError("Duplicate lesson ID")
texts = {}
for lang in languages:
    base = Path("content") / lang
    for kind in kinds:
        for path in (base / kind).glob("M*/*.md"):
            n = path.stem
            if n not in ids or path.parent.name != "M" + n.split(".")[0]:
                raise ValueError(path)
            body = path.read_text().strip()
            if not body or (kind == "lessons" and not body.startswith("# ")):
                raise ValueError(path)
            texts[lang, n, kind] = body
    for n in ids:
        found = sum((lang, n, kind) in texts for kind in kinds)
        if found != len(kinds):
            raise ValueError(f"Incomplete pair: {lang}/{n}")

for lang in languages:
    for corr in (False, True):
        book.render(corr, lang)
out.mkdir(exist_ok=True)
web.build(out, ids, languages, texts)
guided.export(out, texts)
labs.export(out / "Rust-M8-Labs.zip")
for lang, other in (("en", "fr"), ("fr", "en")):
    for kind in kinds:
        for n in ids:
            page = out / lang / kind / f"{n}.html"
            link = f'hreflang="{other}" href="../../{other}/{kind}/{n}.html"'
            if link not in page.read_text():
                raise ValueError(f"Incorrect language link on {page}")
for lang in languages:
    course, solutions, archive = book.BOOKS[lang]
    with ZipFile(out / lang / archive, "w", ZIP_DEFLATED) as z:
        for kit in sorted(out.glob("Rust-M*-Exercises.zip")):
            with ZipFile(kit) as labs_zip:
                for item in labs_zip.namelist():
                    if item.startswith(("LICENSE", "LICENSES/")) and "exercises/" + item in z.namelist():
                        continue
                    z.writestr("exercises/" + item, labs_zip.read(item))
        for name in (course, solutions):
            for ext in ("html", "pdf"):
                f = Path("editions") / f"Rust-V2-{name}.{ext}"
                z.write(f, f.name)
                shutil.copyfile(f, out / lang / f"{name}.{ext}")
for f in out.rglob("*.html"):
    for href in re.findall(r'(?:href|src)="([^"]+)"', f.read_text()):
        if href in web.EXTERNAL_LINKS:
            continue
        path, _, anchor = href.partition("#")
        target = f.parent / path if path else f
        if not target.is_file() or (
            anchor and f'id="{anchor}"' not in target.read_text()
        ):
            raise ValueError(f"{f}: {href}")
