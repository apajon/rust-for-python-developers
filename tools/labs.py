"""Export the tested Rust sources and two separate offline reading paths."""
from html import escape
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

from . import book
from .check import assemble
from .snippets import FILES, LAB_BASE
import re


def export(dest):
    with ZipFile(dest, "w", ZIP_DEFLATED) as z:
        def add(name, value):
            z.writestr("M3/" + name, value)
        for notice in ("LICENSE.md", "LICENSES/MIT.txt", "LICENSES/CC-BY-SA-4.0.txt"):
            add(notice, Path(notice).read_text())
        add("index.html", """<!doctype html><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Rust · M3</title><style>""" + book.css + """</style>
<h1>03 / Ownership</h1>
<p lang="fr"><a href="fr-lessons.html">Cours et travaux pratiques</a>
 · <a href="fr-solutions.html">Corrigés</a></p>
<p lang="en"><a href="en-lessons.html">Lessons and labs</a>
 · <a href="en-solutions.html">Solutions</a></p>""")
        for key, path in FILES.items():
            if key[1:3] != "3." or path.suffix != ".rs":
                continue
            src, _ = assemble(key)
            add(f"{key}/main.rs", src + "\n")
        for kit in ("Exercises", "Solutions"):
            with ZipFile(dest.with_name(f"Rust-M12-{kit}.zip")) as archive:
                for item in archive.namelist():
                    if item.startswith("3."):
                        add(f"{kit}/{item}", archive.read(item))
        for lang in ("fr", "en"):
            fr = lang == "fr"
            base = Path("content") / lang
            for kind in ("lessons", "solutions"):
                course = kind == "lessons"
                label = (("Cours" if course else "Corrigés") if fr else
                         ("Lessons" if course else "Solutions"))
                start = "Retour" if fr else "Back"
                parts = [f'<!doctype html><html lang="{lang}"><meta charset="utf-8">',
                         '<meta name="viewport" content="width=device-width,initial-scale=1">',
                         f'<title>M3 · {label}</title><style>{book.css}</style>',
                         f'<a href="index.html">← {start}</a><h1>03 / {label}</h1>']
                if course:
                    parts.append("<p>" + (
                        "Depuis le dossier M3, ouvre le fichier indiqué sous le bloc. "
                        "Prédis le résultat, compile et exécute seulement si la compilation réussit. "
                        "Les programmes sont indépendants. Certains doivent échouer. "
                        "Le fichier l3.8-2 inclut une implémentation de démonstration. Essaie d’abord de créer la tienne. Le premier exemple se lance ainsi."
                        if fr else
                        "From the M3 folder, open the file linked below each block. "
                        "Predict the outcome, compile and run only on success. Each file stands alone. "
                        "Some are meant to fail. The l3.8-2 file includes a sample implementation. Try writing your own first. Run the first example as follows."
                    ) + "</p><pre>rustc --edition=2024 l3.1-1/main.rs -o lab &amp;&amp; ./lab</pre>")
                kit = "Exercises" if course else "Solutions"
                parts.append(f'<p>Cargo · {kit}/3.1 … {kit}/3.8</p>')
                pages = []
                for p in sorted((base / kind / "M3").glob("*.md")):
                    name = (base / "lessons/M3" / p.name).read_text().splitlines()[0][2:]
                    title = escape(p.stem + " · " + name)
                    parts.append(f'<p><a href="#n{p.stem}">{title}</a></p>')
                    pages.append(f'<section id="n{p.stem}"><h2>{title}</h2>')
                    raw = p.read_text()
                    refs = iter(re.findall(
                        r"^\{\{(?:example (\S+)|(?:starter|validation|answer) \d+\.\d+)\}\}$",
                        raw, re.MULTILINE))
                    if "~~~" in raw:
                        raise ValueError(f"Expected shared blocks in {p}")
                    for typ, text in book.parse(raw):
                        if typ == "table":
                            pages.append(book.table_html(text))
                            continue
                        if text.startswith(LAB_BASE + 'Rust-M'):
                            pages.append(f'<p><a href="Exercises/{p.stem}/Cargo.toml">Exercises/{p.stem}/Cargo.toml</a></p>')
                            continue
                        text = text.replace(f"exercises/{p.stem}", f"Exercises/{p.stem}")
                        tag = {"head":"h3", "body":"p", "code":"pre"}[typ]
                        pages.append(f"<{tag}>{escape(text)}</{tag}>")
                        if typ == "code":
                            k = next(refs)
                            if k and FILES[k].suffix == ".rs":
                                pages.append(f'<a href="{k}/main.rs">{k}/main.rs</a>')
                    pages.append('<p><a href="#">↑</a></p></section>')
                add(f"{lang}-{kind}.html", "".join(parts + pages) + "</html>")
