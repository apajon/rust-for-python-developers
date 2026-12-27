"""Build standalone Cargo kits from the same sources as the books."""
from zipfile import ZipFile, ZIP_DEFLATED

from .snippets import ROOT, expand


def export(out, texts):
    for kind, title in [('lessons', 'Exercises'), ('solutions', 'Solutions')]:
        with ZipFile(out / f'Rust-M10-{title}.zip', 'w', ZIP_DEFLATED) as z:
            for f in [ROOT / 'LICENSE.md', *(ROOT / 'LICENSES').glob('*.txt')]:
                z.write(f, str(f.relative_to(ROOT)))
            for d in sorted((ROOT / 'exercises').glob('[01].?')):
                n = d.name
                for rel in ('Cargo.toml', 'Cargo.lock', 'src/lib.rs', 'tests/validation.rs'):
                    src = d / rel
                    if kind == 'solutions' and rel == 'src/lib.rs':
                        src = ROOT / 'answers' / (n + '.rs')
                    z.write(src, n + '/' + rel)
                if n.startswith('1.'):
                    z.write(d / 'diagnostics/experiment.rs', n + '/diagnostics/experiment.rs')
                for lang, filename in [('fr', 'README.fr.md'), ('en', 'README.md')]:
                    z.writestr(n + '/' + filename, expand(texts[lang, n, kind]) + '\n')
