"""Exercise the actual downloads. Every initial test must reach a stub."""
import subprocess
from tempfile import TemporaryDirectory
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).resolve().parents[1]
for kit in ('Exercises', 'Solutions'):
    with TemporaryDirectory() as tmp:
        with ZipFile(root / f'_site/Rust-M10-{kit}.zip') as z:
            z.extractall(tmp)
        projects = sorted(Path(tmp).glob('*/Cargo.toml'))
        assert len(projects) == 11
        for manifest in projects:
            d = manifest.parent
            count = (d / 'tests/validation.rs').read_text().count('#[test]')
            assert count and all((d / name).is_file() for name in ('README.md','README.fr.md'))
            if d.name.startswith('1.'):
                diagnostic = ['E0384','E0277','E0308','E0308','E0308','E0004','E0308'][int(d.name[-1])-1]
                result = subprocess.run(['rustc','--edition=2024','--emit=metadata',
                                         'diagnostics/experiment.rs'], cwd=d, capture_output=True, text=True)
                assert result.returncode and diagnostic in result.stderr, result.stderr
            for args in (['check','--tests'], ['test'], ['test','--release']):
                p = subprocess.run(['cargo', *args, '--offline', '--locked'], cwd=d,
                                   capture_output=True, text=True, timeout=60)
                log = p.stdout + p.stderr
                if kit == 'Exercises' and args[0] == 'test':
                    assert p.returncode and log.count('not yet implemented') == count, log
                    assert f'{count} failed;' in log, log
                else:
                    assert not p.returncode, log
                    if args[0] == 'test':
                        assert f'{count} passed;' in log, log
            print(kit, d.name, count)
