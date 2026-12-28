"""Check the final release contract and rehearse the publish step without credentials."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import textwrap
from zipfile import ZipFile

from package_release import channel, digest, ROOT

for tag, expected in (("v1.0.0", "stable"), ("v0.2.1-alpha.1", "alpha"),
                      ("v2.1.0-beta.0", "beta"), ("v1.0.0-rc.1", "rc")):
    assert channel(tag) == expected
for bad in ("1.0.0", "v01.2.3", "v1.2", "v1.2.3-rc", "v1.0.0-rc.01",
            "v1.0.0+extra", "v1.0.0/other", "v1.0.0\nBAD=1", "v1.0.0;echo"):
    try:
        channel(bad)
    except ValueError:
        continue
    raise AssertionError(bad)

path = Path(sys.argv[1]).resolve()
meta = json.loads((path / "manifest.json").read_text())
tag = meta["version"]
assert channel(tag) == meta["channel"]
commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
assert meta["commit"] == commit
assert len(meta["assets"]) == 9
assert set(p.name for p in path.iterdir()) == set(meta["assets"]) | {"manifest.json", "SHA256SUMS"}
for key, hash_value in meta["assets"].items():
    assert key.startswith("Rust-" + tag + "-") and digest(path / key) == hash_value
for lang, names in (("FR", ("Cours", "Corriges")), ("EN", ("Course", "Solutions"))):
    with ZipFile(path / f"Rust-{tag}-Books-{lang}.zip") as book:
        assert book.read("M3.zip") == (path / f"Rust-{tag}-Ownership.zip").read_bytes()
        for name in names:
            assert book.read(f"Rust-V2-{name}.pdf") == (path / f"Rust-{tag}-{name}-{lang}.pdf").read_bytes()
            assert tag.encode() in book.read(f"Rust-V2-{name}.html")
        for kind in ("Exercises", "Solutions"):
            with ZipFile(path / f"Rust-{tag}-{kind}.zip") as kit:
                for name in kit.namelist():
                    assert kit.read(name) == book.read(kind.lower()+"/"+name)

workflow = (ROOT / ".github/workflows/pages.yml").read_text()
script = textwrap.dedent(workflow.split("      - name: Verify tag and publish once", 1)[1]
                         .split("        run: |\n", 1)[1])
# Replace gh with a shell function. No network request or remote mutation.
stub = r'''
gh() {
  case "$1 $2" in
    "api repos/$GITHUB_REPOSITORY/git/ref/tags/$GITHUB_REF_NAME")
      echo '{"type":"tag","sha":"abc"}' ;;
    "api repos/$GITHUB_REPOSITORY/git/tags/abc")
      printf '{"type":"commit","sha":"%s"}' "$FAKE_COMMIT" ;;
    "release create")
      printf '%s\n' "$@" > "$TRACE" ;;
    *) exit 91 ;;
  esac
}
'''
with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp) / "assets"
    shutil.copytree(path, work)
    trace = Path(tmp) / "args"
    def simulate(sha, success):
        trace.unlink(missing_ok=True)
        result = subprocess.run(["bash", "-c", stub + script], cwd=work, capture_output=True,
                                env={"PATH": os.environ["PATH"], "GITHUB_REF_NAME": tag,
                                     "GITHUB_REPOSITORY": meta["repository"],
                                     "TRACE": str(trace), "FAKE_COMMIT": sha})
        assert (result.returncode == 0) == success and trace.exists() == success, result
    simulate(commit, True)
    args = trace.read_text().splitlines()
    assert args[:3] == ["release", "create", tag]
    assert "--verify-tag" in args and "--generate-notes" in args
    assert set(p.name for p in work.iterdir()).issubset(args)
    for flag in ("--prerelease", "--latest=false"):
        assert (flag in args) == ("-" in tag)
    simulate("0" * 40, False)
    with next(work.glob("*.zip")).open("ab") as corrupt:
        corrupt.write(b"modified")
    simulate(commit, False)
print("Release package and offline publishing rehearsal passed", tag)
