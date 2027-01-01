"""Build a self-contained review copy for modules 1 through 9 after publish.py."""
import argparse
from base64 import b64encode
from html import escape
from pathlib import Path
import re

from book import BOOKS, css, dest
from snippets import ROOT


def render(lang, module=2):
    def tr(fr, en):
        return fr if lang == "fr" else en

    title = tr("Structures de données", "Data structures")
    if module == 3:
        title = tr("Propriété et emprunts", "Ownership and borrowing")
    if module == 4:
        title = tr("Généricité, traits et composition", "Generics, traits and composition")
    if module == 5:
        title = tr("Gestion des erreurs", "Error handling")
    if module == 6:
        title = tr("Construire et tester une bibliothèque", "Building and testing a library")
    if module == 1:
        title = tr("Fondamentaux de Rust", "Rust fundamentals")
    if module == 7:
        title = tr("Closures et événements synchrones", "Closures and synchronous events")
    if module == 8:
        title = tr("De Rust à Python avec PyO3", "From Rust to Python with PyO3")
    if module == 9:
        title = tr("Projet final · EclipseTracker", "Final project · EclipseTracker")
    toc = tr("Sommaire", "Contents")
    labels = [tr("Cours", "Lessons"), tr("Corrigés", "Solutions")]
    extra = """
    html {scroll-padding-top:4em}
    body {padding-top:0;overflow-wrap:anywhere}
    pre {overflow-wrap:normal;white-space:pre;line-height:1.45}
    header {border:0} h1 {font-size:clamp(2em,6vw,3em);margin:.3em 0}
    .bar {position:sticky;top:0;background:#172f40;padding:.65rem 1rem;
          font:600 15px/1.6 system-ui;display:flex;justify-content:space-between}
    .bar a {color:white} nav a {padding:.4em 0}
    .kit {color:white;background:#00685f;padding:.65em 1em;
          display:inline-block;border-radius:.4em;font:600 .85rem system-ui}
    .hint {font:1rem/1.5 system-ui}
    @media print {.bar,.kit {display:none} pre {white-space:pre-wrap}}
    """
    out = [f'<!doctype html><html lang="{lang}"><meta charset="utf-8">',
           '<meta name="viewport" content="width=device-width, initial-scale=1">',
           f'<title>Rust · {module:02} · {title}</title><style>{css}{extra}</style>',
           f'<body><div class="bar"><a href="#toc">{module:02} · {toc}</a>',
           f'<a href="#c1">{labels[0]}</a><a href="#s1">{labels[1]}</a></div>',
           f'<header><small>RUST / PYTHON &nbsp; • &nbsp; {module:02}</small>',
           f'<h1>{title}</h1>',
           '<p class="hint">'+tr("Du rapport de trajectoire au registre de mesures. Les huit leçons précèdent les corrigés. Les archives Cargo sont incluses dans cette page.",
           "From trajectory reports to a measurement registry. Eight lessons followed by solutions. Both Cargo archives are embedded in this page.")+'</p></header>']
    if module == 3:
        labs = "Rust-M8-Labs.zip"
        data = b64encode((ROOT / "_site" / labs).read_bytes()).decode()
        intro = tr("Huit leçons, puis les corrigés. Les projets Cargo et les 63 expériences sont inclus dans cette page.",
                   "Eight lessons followed by solutions. Cargo projects and all 63 experiments are embedded in this page.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
        out.append(f'<a class="kit" download="{labs}" href="data:application/zip;base64,{data}">{labs}</a> ')
    if module == 4:
        intro = tr("Cinq leçons, puis les corrigés. Les deux archives Cargo regroupent les modules 4 et 5. Ouvre les dossiers 4.1 à 4.5.",
                   "Five lessons followed by solutions. Both Cargo archives cover Modules 4 and 5. Open folders 4.1 through 4.5.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
    if module == 5:
        intro = tr("Quatre leçons, puis les corrigés. Les archives Cargo sont intégrées. Ouvre les dossiers 5.1 à 5.4.",
                   "Four lessons followed by solutions. Cargo archives are embedded. Open folders 5.1 through 5.4.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
    if module == 6:
        intro = tr("Quatre leçons, puis les corrigés. Ouvre les dossiers 6.1 à 6.4 des archives intégrées.",
                   "Four lessons followed by solutions. Open folders 6.1 through 6.4 in the embedded archives.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
    if module == 1:
        intro = tr("Sept leçons suivies des corrigés. Le bras 2R se trouve dans le dossier 1.7 des archives intégrées.",
                   "Seven lessons followed by solutions. Find the two-link arm in folder 1.7 of the embedded archives.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
    if module == 7:
        intro = tr("Les deux archives intégrées contiennent le registre 6.4 et les quatre ateliers 7.1 à 7.4.",
                   "Both embedded archives include the 6.4 registry and labs 7.1 through 7.4.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
    if module == 8:
        intro = tr("Huit ateliers et leurs corrigés. Les sources sont incluses. Prépare les dépendances avant de travailler hors ligne.",
                   "Eight labs and their solutions. Sources are embedded. Prepare dependencies before going offline.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
    if module == 9:
        intro = tr("Deux leçons, un seul projet. Garde le même dossier pour les neuf tâches.",
                   "Two lessons, one project. Keep the same folder for all nine tasks.")
        out[-1] = f'<p class="hint">{intro}</p></header>'
    sections = []
    for i, prefix in enumerate("cs"):
        book = (dest / f"Rust-V2-{BOOKS[lang][i]}.html").read_text()
        kit = "Solutions" if i else "Exercises"
        milestone = {6: 14, 7: 14, 8: 15, 9: 16}.get(module, min(module + 9, 13))
        name = f"Rust-M{milestone}-{kit}.zip"
        data = b64encode((ROOT / "_site" / name).read_bytes()).decode()
        heading = labels[i]
        link = tr("Télécharger", "Download") + " · " + name
        group = "solutions" if i else "toc"
        out.append(f'<nav id="{group}"><h2>{heading}</h2>')
        for j in range(1, {1: 8, 4: 6, 5: 5, 6: 5, 7: 5, 9: 3}.get(module, 9)):
            key = prefix + str(j)
            raw = book.split(f'<section id="l{module}.{j}">', 1)[1].split('<footer>', 1)[0]
            subtitle = raw.split("<h2>")[1].split("</h2>")[0]
            out.append(f'<a href="#{key}">{subtitle}</a>')
            raw = re.sub(r'<a href="https://[^"]+\.zip">.*?</a>',
                         f'<a href="#kit{i}">{escape(link)}</a>', raw)
            other = "cs"[1-i] + str(j)
            sections.append(f'<section id="{key}">{raw}<footer>'
                            f'<a href="#toc">↑ {toc}</a> · '
                            f'<a href="#{other}">{labels[1-i]} {module}.{j}</a>'
                            '</footer></section>')
        out.append(f'</nav><a class="kit" id="kit{i}" download="{name}" '
                   f'href="data:application/zip;base64,{data}">{link}</a>')
        if not i:
            out.extend(sections)
            sections.clear()
    return ''.join(out + sections + ['</body></html>'])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--lang", choices=BOOKS, default="fr")
    parser.add_argument("--module", type=int, choices=(1, 2, 3, 4, 5, 6, 7, 8, 9), default=2)
    args = parser.parse_args()
    args.output.write_text(render(args.lang, args.module), encoding="utf-8")
