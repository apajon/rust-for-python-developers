"""Static reader with a language-specific local search index."""

import json
import re
import shutil
from html import escape as esc
from pathlib import Path
from pygments import highlight
from pygments.formatters import HtmlFormatter
from pygments.lexers import get_lexer_by_name
from . import book
from .snippets import expand, LAB_BASE, LAB_KITS, lab_url, NO_KIT


COFFEE = "https://buymeacoffee.com/adrienpajon"
REPO = "https://github.com/apajon/rust-for-python-developers"
RELEASES = REPO + "/releases"
EXTERNAL_LINKS = {RELEASES, COFFEE, REPO, REPO + "/blob/main/LICENSE.md"}


EXTERNAL_LINKS.update(lab_url(n) for n in LAB_KITS)


def article(text, fr):
    types = iter(re.findall(r"^~~~(\w+)", expand(text), re.M))
    body = []
    toc = []
    for typ, v in book.parse(text):
        if typ == "table":
            body.append(book.table_html(v))
        elif typ == "head":
            anchor = f"s{len(toc) + 1}"
            toc.append(f'<a href="#{anchor}">{esc(v)}</a>')
            body.append(f'<h3 id="{anchor}">{esc(v)}</h3>')
        elif typ == "body" and v.startswith(LAB_BASE + 'Rust-M'):
            file = v.removeprefix(LAB_BASE)
            label = "Télécharger les exercices" if fr else "Download exercises"
            body.append(f'<p><a class="btn" download href="../../{esc(file)}">{label} · {esc(file)} ↓</a></p>')
        elif typ == "body":
            body.append(f"<p>{esc(v)}</p>")
        else:
            lang = next(types)
            lexer = get_lexer_by_name(lang, stripnl=False, ensurenl=False)
            code = highlight(v, lexer, HtmlFormatter(nowrap=True)).rstrip("\n")
            body.append(
                f'<figure><div class="tool">{lang.upper()}<button class="copy">{"Copier" if fr else "Copy"}</button></div><pre tabindex="0"><code>{code}</code></pre></figure>'
            )
    return "".join(body), "".join(toc)


def build(out, ids, languages, texts):
    for file in ("site.css", "reader.js", "language.js", "arm.svg"):
        shutil.copyfile(Path("templates") / file, out / file)
    with (out / "site.css").open("a") as style:
        style.write("\n" + book.table_css)
    for lang in languages:
        fr = lang == "fr"

        def t(a, b):
            return a if fr else b

        alt = t("en", "fr")
        name = t("Rust pour développeurs Python", "Rust for Python Developers")
        dest = out / lang
        dest.mkdir(exist_ok=True)
        visible = [n for n in ids if (lang, n, "lessons") in texts]
        titles = {n: texts[lang, n, "lessons"].splitlines()[0][2:] for n in visible}
        modules = (Path("content") / lang / "modules.txt").read_text().splitlines()
        index = [
            dict(
                id=n,
                title=titles[n],
                module=modules[int(n.split(".")[0])],
                text=" ".join(" ".join(cell for row in v for cell in row) if k == "table" else v for k, v in book.parse(texts[lang, n, "lessons"])),
            )
            for n in visible
        ]
        (dest / "search.js").write_text(
            "window.courseIndex=" + json.dumps(index, ensure_ascii=False) + ";"
        )
        progress = '<div class="progress"><div id="count"></div><div class="track"><i></i></div></div>'

        def nav(prefix, current=""):
            items = []
            for i, module in enumerate(modules):
                rows = [
                    f'<a class="entry" data-id="{n}" '
                    + ('aria-current="page" ' if current == n else "")
                    + f'href="{prefix}lessons/{n}.html"><span>{n}</span>{esc(titles[n])}</a>'
                    for n in visible
                    if n.startswith(f"{i}.")
                ]
                if rows:
                    opened = current.startswith(f"{i}.") or (
                        not current and i == 0
                    )
                    items.append(
                        f"<details{' open' if opened else ''}><summary><b>{i:02}</b>{esc(module)}</summary>{''.join(rows)}</details>"
                    )
            return "".join(items)

        def page(title, body, kind="", n="", root=False):
            base = "" if root else "../../" if n else "../"
            local = "en/" if root else "../" if n else ""
            target = (
                f"{kind}/{n}.html" if n and (alt, n, kind) in texts else "index.html"
            )
            altlabel = alt.upper()
            button = t("Rechercher", "Search")
            menu = (
                '<button class="icon menu" aria-controls="sidebar" aria-expanded="false" aria-label="Menu">☰</button>'
                if n
                else ""
            )
            preference = '<script src="language.js"></script>' if root else ""
            return f"""<!doctype html><html lang="{lang}"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>{esc(title)}</title>
{preference}<link rel="stylesheet" href="{base}site.css">
<script src="{local}search.js" defer></script><script src="{base}reader.js" defer></script></head>
<body data-id="{n}" data-prefix="{local}" data-kind="{kind}">
<header class="bar"><div class="top">{menu}<a class="brand" aria-label="{name}" href="{local}index.html"><b>{{r}}</b><span>Rust for Python Developers</span></a>
<button class="find" aria-label="{button}"><svg width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="7" cy="7" r="5.5"/><path d="M11 11l6 6"/></svg><span>{button}</span><kbd>/</kbd></button>
<a hreflang="{alt}" href="{base}{alt}/{target}">{altlabel}</a>
<button class="icon theme" aria-label="{t("Changer de thème", "Toggle theme")}">☾</button></div></header>
{body}
<dialog aria-label="{button}"><div class="row"><input type="search" aria-label="{button}" placeholder="{t("Notion, code ou numéro de leçon", "Topic, code or lesson number")}"><button class="icon close" aria-label="{t("Fermer", "Close")}">×</button></div><div id="results"></div></dialog>
</body></html>"""

        def footer():
            return f"""<footer class="course-footer">
<div><strong>Adrien Pajon</strong><br>
<a href="{REPO}">GitHub</a> · <a href="{REPO}/blob/main/LICENSE.md">{t("Licences","Licensing")}</a></div>
<a class="coffee" href="{COFFEE}" rel="noopener noreferrer">
<svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M4 8h13v6a6 6 0 0 1-6 6h-1a6 6 0 0 1-6-6zM17 9h2a3 3 0 0 1 0 6h-2M8 3v2m5-2v2M3 22h16"/></svg>
{t("M’offrir un café","Buy me a coffee")}</a></footer>"""

        def home(root):
            pre = "en/" if root else ""
            image = "" if root else "../"
            headline = t(
                "Rust pour<br><em>développeurs Python</em>",
                "Rust for<br><em>Python Developers</em>",
            )
            desc = t(
                "Du premier programme au module Python natif, explore Rust en programmant un bras robotisé et un registre de données avec PyO3.",
                "Learn Rust by modelling a two-link robot, building an event-driven registry and importing your own native extension into Python with PyO3.",
            )
            docs = (
                f"""<section id="books"><h2>Livres et annexes</h2><p>Deux volumes au format Lettre, avec marges pour reliure recto verso.</p>
<div class="actions"><a class="btn" href="{pre}Cours.pdf">Cours · PDF ↓</a><a class="btn" href="{pre}Corriges.pdf">Corrigés · PDF ↓</a><a class="btn" href="{pre}livres.zip">HTML + PDF · ZIP ↓</a><a class="btn" href="{pre}Corriges.html#toc">Annexes et solutions →</a></div></section>"""
                if fr
                else f"""<section id="books"><h2>Books and appendices</h2><p>Two US Letter volumes with mirrored margins for double-sided printing and binding.</p>
<div class="actions"><a class="btn" href="{pre}Course.pdf">Course · PDF ↓</a><a class="btn" href="{pre}Solutions.pdf">Solutions · PDF ↓</a><a class="btn" href="{pre}books.zip">HTML + PDF · ZIP ↓</a><a class="btn" href="{pre}Solutions.html#toc">Appendices and solutions →</a></div></section>"""
            )
            history = t("Toutes les éditions sur GitHub", "All editions on GitHub")
            docs += f'<p><a class="btn" href="{RELEASES}">{history} →</a></p>'
            lab_url = ("" if root else "../") + "Rust-M8-Labs.zip"
            lab_text = t("Module 3 · 63 expériences rustc", "Module 3 · 63 rustc experiments")
            docs += f'<p><a class="btn" href="{lab_url}">{lab_text} · ZIP ↓</a></p>'
            base = "" if root else "../"
            labels = ("Exercices", "Corrigés") if fr else ("Exercises", "Solutions")
            for title, label in zip(("Exercises", "Solutions"), labels):
                docs += f'<p><a class="btn" href="{base}Rust-M10-{title}.zip">Cargo · 0 + 1 · {label} ↓</a></p>'
                docs += f'<p><a class="btn" href="{base}Rust-M11-{title}.zip">Cargo · 2 · {label} ↓</a></p>'
                docs += f'<p><a class="btn" href="{base}Rust-M12-{title}.zip">Cargo · 3 · {label} ↓</a></p>'
                docs += f'<p><a class="btn" href="{base}Rust-M13-{title}.zip">Cargo · 4 + 5 · {label} ↓</a></p>'
                docs += f'<p><a class="btn" href="{base}Rust-M14-{title}.zip">Cargo · 6 + 7 · {label} ↓</a></p>'
                docs += f'<p><a class="btn" href="{base}Rust-M15-{title}.zip">Rust + Python · 8 · {label} ↓</a></p>'
                docs += f'<p><a class="btn" href="{base}Rust-M16-{title}.zip">OrbitLab · 9 · {label} ↓</a></p>'
            secondary = f'<a class="btn" href="#books">{t("Livres hors ligne", "Offline books")} ↓</a>'
            return page(
                name,
                f"""<main class="cover"><div class="hero"><div>
<div class="tag">{t("Formation pratique", "Hands-on course")} &nbsp; / &nbsp; Rust 2024 · PyO3</div>
<h1>{headline}</h1><p>{desc}</p><div class="actions">
<a id="resume" class="btn primary" href="{pre}lessons/{visible[0]}.html">{t("Commencer", "Start reading")} →</a>{secondary}</div></div>
<img src="{image}arm.svg" alt="{t("Schéma du bras à deux articulations", "Two-link arm diagram")}"></div>
<div class="end"><h2>{t("Parcours", "Curriculum")}</h2>{progress}</div>
<nav>{nav(pre)}</nav>{docs}{footer()}<p class="notice" role="status"></p></main>""",
                root=root,
            )

        (dest / "index.html").write_text(home(False))
        if lang == "en":
            (out / "index.html").write_text(home(True))
        for kind in ("lessons", "solutions"):
            folder = dest / kind
            folder.mkdir(exist_ok=True)
            course = kind == "lessons"
            label = t("Leçon", "Lesson") if course else t("Corrigé", "Solution")
            for pos, n in enumerate(visible):
                content, toc = article(texts[lang, n, kind], fr)
                pair = "solutions" if course else "lessons"
                link = (
                    t("Voir le corrigé", "View solution")
                    if course
                    else t("Retour au cours", "Back to lesson")
                )
                actions = f'<a class="btn" href="../{pair}/{n}.html">{link} →</a>'
                if course:
                    actions = (
                        f'<button id="complete" class="btn primary" aria-pressed="false">{t("Marquer comme terminée", "Mark complete")}</button>'
                        + actions
                    )
                if n[0] in LAB_KITS and n not in NO_KIT and not course:
                    milestone = LAB_KITS[n[0]]
                    kit = "Exercises" if course else "Solutions"
                    actions += f'<a class="btn" href="../../Rust-{milestone}-{kit}.zip">Cargo · ZIP ↓</a>'
                prev = (
                    f'<a href="{visible[pos - 1]}.html">← {visible[pos - 1]} · {esc(titles[visible[pos - 1]])}</a>'
                    if pos
                    else ""
                )
                nxt = (
                    f'<a href="{visible[pos + 1]}.html">{visible[pos + 1]} · {esc(titles[visible[pos + 1]])} →</a>'
                    if pos + 1 < len(visible)
                    else ""
                )
                section = esc(modules[int(n.split(".")[0])])
                body = f"""<div class="reader"><aside id="sidebar">{progress}<nav>{nav("../", n)}</nav></aside>
<main><article><div class="tag">{label} {n} &nbsp; / &nbsp; {section}</div><h1>{esc(titles[n])}</h1>{content}
<div class="actions">{actions}</div><p role="status" class="notice"></p>
<div class="pager">{prev}{nxt}</div>{footer()}</article></main>
<nav class="toc"><small>{t("Sur cette page", "On this page")}</small>{toc}</nav></div>"""
                (folder / f"{n}.html").write_text(
                    page(f"{label} {n} · {titles[n]} | {name}", body, kind, n)
                )
