"""Package the validated lab files without building an extra source tree."""
from html import escape
from pathlib import Path
from zipfile import ZipFile

from .book import BOOKS, css
from .snippets import LAB_KITS, NO_KIT


def include(z, out, ids, lang):
    fr = lang == "fr"
    def t(a, b):
        return a if fr else b

    for milestone in sorted(set(LAB_KITS.values())):
        for folder, kind in (("exercises", "Exercises"), ("solutions", "Solutions")):
            with ZipFile(out / f"Rust-{milestone}-{kind}.zip") as kit:
                for name in kit.namelist():
                    target = folder + "/" + name
                    if target in z.NameToInfo:
                        if not name.startswith("LICENSE") or z.read(target) != kit.read(name):
                            raise ValueError(target)
                        continue
                    z.writestr(target, kit.read(name))
    for name in ("Cargo.toml", "Cargo.lock", "src/main.rs"):
        path = Path("projects/robot") / name
        z.write(path, "solutions/robot/" + name)
    z.write(out / "Rust-M8-Labs.zip", "M3.zip")
    course, answers, _ = BOOKS[lang]
    rows = []
    for n in ids:
        title = (Path("content") / lang / "lessons" / ("M" + n[0]) / (n + ".md")).read_text().splitlines()[0][2:]
        d = n if n[0] != "9" else "orbitlab"
        if n in NO_KIT:
            rows.append(f'<li><a href="Rust-V2-{course}.html#l{n}">{n} · {escape(title)}</a></li>')
            continue
        rows.append(f'<li><a href="Rust-V2-{course}.html#l{n}">{n} · {escape(title)}</a>'
                    f'<br><code>exercises/{d}/</code></li>')
    start = t("Rust pour développeurs Python", "Rust for Python Developers")
    page = f"""<!doctype html><html lang="{lang}"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{start}</title><style>{css}li{{margin-bottom:.8em}}code{{font-size:.85em}}</style>
<h1>{start}</h1>
<p><a href="Rust-V2-{course}.html#toc">{t('Cours','Course')} · HTML</a> ·
<a href="Rust-V2-{course}.pdf">PDF</a></p>
<p>{t('Ouvre le dossier indiqué dans ton éditeur. Lis README.fr.md. Les fichiers sont déjà extraits. Ignore les boutons de téléchargement du livre. Pour 9.1 et 9.2, continue dans le même projet.', 'Open the listed folder in your editor and read README.md. Your files are already extracted. Skip the book’s download buttons. Keep the same project for 9.1 and 9.2.')}</p>
<p>{t('La lecture ne demande aucune connexion. Installe Rust stable avant de partir. Les modules 8 et 9 nécessitent aussi uv, CPython 3.12 et les dépendances Cargo et Python. Prépare chaque environnement en ligne.', 'Reading requires no connection. Install stable Rust ahead of time. Modules 8 and 9 also require uv, CPython 3.12 and the Cargo and Python dependencies. Prepare each environment online.')}</p>
<p>{t('Impression au format Lettre, taille réelle, recto verso sur le bord long. Imprime chaque volume séparément, couverture au recto.', 'Print at actual size on US Letter, duplex on the long edge. Start each volume separately with its cover on a right-hand page.')}</p>
<p><a href="M3.zip">M3.zip</a> · {t('63 expériences supplémentaires. Après extraction, ouvre M3/index.html.', '63 extra experiments. Extract and open M3/index.html.')}</p>
<ul>{''.join(rows)}</ul>
<details><summary>{t('Après ton essai · corrigés','After your attempt · solutions')}</summary>
<p><a href="Rust-V2-{answers}.html#toc">HTML</a> · <a href="Rust-V2-{answers}.pdf">PDF</a></p>
<p>{t('Remplace exercises/ par solutions/ dans le chemin indiqué. Le robot complet est dans solutions/robot/. Garde tes sources séparées.', 'Replace exercises/ with solutions/ in each path above. The complete robot is in solutions/robot/. Keep your own sources separate.')}</p></details></html>"""
    z.writestr("index.html", page)
