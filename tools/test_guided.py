"""Exercise the actual downloads. Every initial test must reach a stub."""
import subprocess
from tempfile import TemporaryDirectory
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).resolve().parents[1]
def check(milestone, expected, kit):
    with TemporaryDirectory() as tmp:
        with ZipFile(root / f'_site/Rust-{milestone}-{kit}.zip') as z:
            z.extractall(tmp)
        projects = sorted(Path(tmp).glob('*/Cargo.toml'))
        assert len(projects) == expected
        for manifest in projects:
            d = manifest.parent
            count = (d / 'tests/validation.rs').read_text().count('#[test]')
            assert count and all((d / name).is_file() for name in ('README.md','README.fr.md'))
            if not d.name.startswith('0.'):
                diagnostic = {
                    "1": ["E0384","E0277","E0308","E0308","E0308","E0004","E0308"],
                    "2": ["E0063","E0596","E0004","E0369","E0277","E0599","E0308","E0004"],
                    "3": ["E0597","E0382","E0204","E0502","E0499","E0515","E0040","E0502"],
                    "4": ["E0308","E0369","E0271","E0308","E0616"],
                    "5": ["E0308","E0277","E0277","E0502"],
                    "6": ["E0603","E0425","E0425","E0616"],
                    "7": ["E0308","E0382","E0373","E0004"],
                }[d.name[0]][int(d.name[-1])-1]
                result = subprocess.run(['rustc','--edition=2024','--emit=metadata',
                                         'diagnostics/experiment.rs'], cwd=d, capture_output=True, text=True)
                assert result.returncode and diagnostic in result.stderr, result.stderr
                for lang in ("fr", "en"):
                    path = root / "content" / lang / "solutions" / ("M" + d.name[0]) / (d.name + ".md")
                    assert diagnostic in path.read_text(), (path, diagnostic)
            for args in (['check','--tests'], ['test'], ['test','--release']):
                if kit == 'Exercises' and args[0] == 'test':
                    args = args + ['--test', 'validation']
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
            if milestone == "M14":
                def cargo(*args):
                    subprocess.run(["cargo", *args], cwd=d, check=True, timeout=60)
                cargo("check","--offline","--locked","--all-targets","--all-features")
                if kit == "Solutions":
                    cargo("fmt","--check")
                    cargo("clippy","--offline","--locked","--all-targets","--all-features","--","-D","warnings")
                    if d.name in ("6.3", "6.4"):
                        cargo("test","--offline","--locked","--no-default-features")
                        cargo("test","--offline","--locked","--all-features")
                    if (d / "examples/read.rs").exists():
                        output = subprocess.check_output(["cargo","run","--offline","--locked",
                            "--example","read","--all-features"], cwd=d, text=True)
                        assert output.splitlines() == (["Some(2.0)", "count=1"] if d.name in ("6.3", "6.4") else ["Some(2.0)"])
                    if d.name == "6.4":
                        subprocess.run(["sh","audit.sh"],cwd=d,check=True,timeout=90)
            print(kit, d.name, count)


if __name__ == "__main__":
    for milestone, count in [("M10", 11), ("M11", 8), ("M12", 8), ("M13", 9), ("M14", 8)]:
        for kit in ("Exercises", "Solutions"):
            check(milestone, count, kit)
