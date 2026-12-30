"""Build a self-contained module 2 review copy after publish.py."""
import argparse
from base64 import b64encode
from html import escape
from pathlib import Path
import re

from book import BOOKS, css, dest
from snippets import ROOT


def render(lang):
    def tr(fr, en):
        return fr if lang == "fr" else en

    title = tr("Structures de données", "Data structures")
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
           f'<title>Rust · 02 · {title}</title><style>{css}{extra}</style>',
           f'<body><div class="bar"><a href="#toc">02 · {toc}</a>',
           f'<a href="#c1">{labels[0]}</a><a href="#s1">{labels[1]}</a></div>',
           '<header><small>RUST / PYTHON &nbsp; • &nbsp; 02</small>',
           f'<h1>{title}</h1>',
           '<p class="hint">'+tr("Du rapport de trajectoire au registre de mesures. Les huit leçons précèdent les corrigés. Les archives Cargo sont incluses dans cette page.",
           "From trajectory reports to a measurement registry. Eight lessons followed by solutions. Both Cargo archives are embedded in this page.")+'</p></header>']
    sections = []
    for i, prefix in enumerate("cs"):
        book = (dest / f"Rust-V2-{BOOKS[lang][i]}.html").read_text()
        kit = "Solutions" if i else "Exercises"
        name = f"Rust-M11-{kit}.zip"
        data = b64encode((ROOT / "_site" / name).read_bytes()).decode()
        heading = labels[i]
        link = tr("Télécharger", "Download") + " · " + name
        group = "solutions" if i else "toc"
        out.append(f'<nav id="{group}"><h2>{heading}</h2>')
        for j in range(1, 9):
            key = prefix + str(j)
            raw = book.split(f'<section id="l2.{j}">', 1)[1].split('<footer>', 1)[0]
            subtitle = raw.split("<h2>")[1].split("</h2>")[0]
            out.append(f'<a href="#{key}">{subtitle}</a>')
            raw = re.sub(r'<a href="https://[^"]+\.zip">.*?</a>',
                         f'<a href="#kit0">{escape(link)}</a>', raw)
            other = "cs"[1-i] + str(j)
            sections.append(f'<section id="{key}">{raw}<footer>'
                            f'<a href="#toc">↑ {toc}</a> · '
                            f'<a href="#{other}">{labels[1-i]} 2.{j}</a>'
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
    args = parser.parse_args()
    args.output.write_text(render(args.lang), encoding="utf-8")
