"""Build standalone Cargo kits from the same sources as the books."""
from zipfile import ZipFile, ZIP_DEFLATED

from .snippets import ROOT, expand


def export(out, texts):
    for milestone, pattern in [("M10", "[01].?"), ("M11", "2.?"), ("M12", "3.?"), ("M13", "[45].?")]:
        export_module(out, texts, milestone, pattern)


def export_module(out, texts, milestone, pattern):
    for kind, title in [('lessons', 'Exercises'), ('solutions', 'Solutions')]:
        with ZipFile(out / f'Rust-{milestone}-{title}.zip', 'w', ZIP_DEFLATED) as z:
            for f in [ROOT / 'LICENSE.md', *(ROOT / 'LICENSES').glob('*.txt')]:
                z.write(f, str(f.relative_to(ROOT)))
            for d in sorted((ROOT / 'exercises').glob(pattern)):
                n = d.name
                for rel in ('Cargo.toml', 'Cargo.lock', 'src/lib.rs', 'tests/validation.rs'):
                    src = d / rel
                    if kind == 'solutions' and rel == 'src/lib.rs':
                        src = ROOT / 'answers' / (n + '.rs')
                    z.write(src, n + '/' + rel)
                if not n.startswith('0.'):
                    z.write(d / 'diagnostics/experiment.rs', n + '/diagnostics/experiment.rs')
                for lang, filename in [('fr', 'README.fr.md'), ('en', 'README.md')]:
                    text = texts[lang, n, kind]
                    if kind == 'lessons':
                        start = text.index('{{download ')
                        end = text.index('\n\n', text.index('}}', start) + 4)
                        here = ('Tu as déjà le projet. Ouvre un terminal dans ce dossier, à côté de Cargo.toml.'
                                if lang == 'fr' else 'You already have the project. Open a terminal here beside Cargo.toml.')
                        text = text[:start] + here + text[end:]
                    z.writestr(n + '/' + filename, expand(text) + '\n')
