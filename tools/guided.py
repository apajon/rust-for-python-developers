"""Build standalone Cargo kits from the same sources as the books."""
from zipfile import ZipFile, ZIP_DEFLATED

from .snippets import ROOT, expand, lab_files, lab_source


def export(out, texts):
    orbitlab(out, texts)
    for milestone, pattern in [("M10", "[01].?"), ("M11", "2.?"), ("M12", "3.?"), ("M13", "[45].?"), ("M14", "[67].?"), ("M15", "8.?")]:
        export_module(out, texts, milestone, pattern)


def export_module(out, texts, milestone, pattern):
    for kind, title in [('lessons', 'Exercises'), ('solutions', 'Solutions')]:
        with ZipFile(out / f'Rust-{milestone}-{title}.zip', 'w', ZIP_DEFLATED) as z:
            for f in [ROOT / 'LICENSE.md', *(ROOT / 'LICENSES').glob('*.txt')]:
                z.write(f, str(f.relative_to(ROOT)))
            for d in sorted((ROOT / 'exercises').glob(pattern)):
                n = d.name
                for path in lab_files(d):
                    src = lab_source(d, path, kind == "solutions")
                    z.write(src, n + '/' + str(path.relative_to(d)))
                for lang, filename in [('fr', 'README.fr.md'), ('en', 'README.md')]:
                    text = texts[lang, n, kind]
                    if kind == 'lessons':
                        start = text.index('{{download ')
                        end = text.index('\n\n', text.index('}}', start) + 4)
                        here = ('Tu as déjà le projet. Ouvre un terminal dans ce dossier, à côté de Cargo.toml.'
                                if lang == 'fr' else 'You already have the project. Open a terminal here beside Cargo.toml.')
                        if n.startswith("0."):
                            here = ("Pour le complément uniquement, ouvre src/lib.rs dans ce dossier extrait."
                                    if lang == "fr" else "For the optional lab only, open src/lib.rs in this extracted folder.")
                        text = text[:start] + here + text[end:]
                    z.writestr(n + '/' + filename, expand(text) + '\n')


def orbitlab(out, texts):
    import re
    base = ROOT / "projects/orbitlab"
    files = ("core/Cargo.toml", "core/Cargo.lock", "core/src/lib.rs",
             "native/Cargo.toml", "native/Cargo.lock", "native/pyproject.toml",
             "native/src/lib.rs", "reference.py", "demo.py", "bench.py",
             "tests/test_contract.py", "tests/test_prediction.py", "replay.py")
    for kind, title in (("lessons", "Exercises"), ("solutions", "Solutions")):
        with ZipFile(out / f"Rust-M16-{title}.zip", "w", ZIP_DEFLATED) as z:
            for f in [ROOT / "LICENSE.md", *(ROOT / "LICENSES").glob("*.txt")]:
                z.write(f, str(f.relative_to(ROOT)))
            seen = []
            def block(m):
                indent, n, body = m.groups()
                seen.append(n)
                if kind == "solutions":
                    return body
                stub = {
                    "1": "expected = []  # TODO 1",
                    "6": 'let e: Change = todo!("6");',
                    "7": 'todo!("7");',
                    "8": 'todo!("8");',
                }.get(n, f'todo!("{n}")')
                return indent + stub + "\n"
            for name in files:
                src = (base / name).read_text()
                src = re.sub(r"^( *)(?://|#) BEGIN (\d)\n(.*?)^ *(?://|#) END\n",
                             block, src, flags=re.M | re.S)
                z.writestr("orbitlab/" + name, src)
            assert sorted(seen) == list("123456789")
            for lang, filename in (("en", "README.md"), ("fr", "README.fr.md")):
                body = "\n\n".join(texts[lang, n, kind] for n in ("9.1", "9.2"))
                body = re.sub(r"\{\{download 9\.\d\}\}\n\n.*?\n\n", "", body)
                z.writestr("orbitlab/" + filename, expand(body) + "\n")
