"""Package a tested Pages build for GitHub Releases. Never contacts GitHub."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo

ROOT = Path(__file__).resolve().parents[1]
NUMBER = r"(?:0|[1-9][0-9]*)"
TAG = re.compile(rf"v{NUMBER}\.{NUMBER}\.{NUMBER}(?:-(alpha|beta|rc)\.{NUMBER})?")


def channel(tag):
    match = TAG.fullmatch(tag)
    if not match or len(tag) > 48:
        raise ValueError("Expected vX.Y.Z with optional -alpha.N, -beta.N or -rc.N")
    return match[1] or "stable"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def archive(path, files):
    with ZipFile(path, "w") as z:
        for key in sorted(files):
            info = ZipInfo(key)
            info.external_attr = 0o100644 << 16
            z.writestr(info, files[key], compress_type=ZIP_DEFLATED)
    with ZipFile(path) as z:
        if z.testzip() is not None:
            raise ValueError(path)


def build(tag, repo, output):
    import book
    import tomllib
    from snippets import NO_KIT
    ids = tomllib.loads((ROOT / "curriculum/lessons.toml").read_text())["lessons"]
    download_count = len(set(ids) - NO_KIT)
    import pymupdf
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repo):
        raise ValueError(repo)
    track = channel(tag)
    version = "Rust-" + tag
    output.mkdir(parents=True, exist_ok=True)
    if any(output.iterdir()):
        raise ValueError(f"Use an empty directory: {output}")
    site = ROOT / "_site"
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    base = f"https://github.com/{repo}/releases/download/{tag}/"
    exercise_url = base + version + "-Exercises.zip"
    kits = {}
    with TemporaryDirectory() as tmp:
        for lang, (course, answers, name) in book.BOOKS.items():
            with ZipFile(site / lang / name) as z:
                files = {key: z.read(key) for key in z.namelist()}
            for folder in ("exercises", "solutions"):
                subset = {key.split("/", 1)[1]: data for key, data in files.items()
                          if key.startswith(folder + "/")}
                if not subset or kits.setdefault(folder, subset) != subset:
                    raise ValueError("Language kits differ")
            for corr, volume in enumerate((course, answers)):
                book.render(bool(corr), lang, dest=Path(tmp), version=tag, exercise_url=exercise_url)
                for ext in ("pdf", "html"):
                    key = f"Rust-V2-{volume}.{ext}"
                    data = files[key] = (Path(tmp) / key).read_bytes()
                    if ext == "html":
                        if data.count(exercise_url.encode()) != (0 if corr else download_count):
                            raise ValueError(key)
                    else:
                        with pymupdf.open(stream=data, filetype="pdf") as pdf:
                            urls = [link["uri"] for page in pdf for link in page.get_links() if "uri" in link]
                            if urls != ([exercise_url] * (0 if corr else download_count)):
                                raise ValueError(key)
                        (output / f"{version}-{volume}-{lang.upper()}.pdf").write_bytes(data)
            archive(output / f"{version}-Books-{lang.upper()}.zip", files)
    for folder, content in kits.items():
        archive(output / f"{version}-{folder.title()}.zip", content)
    (output / f"{version}-Ownership.zip").write_bytes((site/"Rust-M8-Labs.zip").read_bytes())
    manifest = dict(version=tag, channel=track, repository=repo, commit=commit,
                    assets={p.name: digest(p) for p in sorted(output.iterdir())})
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    (output / "SHA256SUMS").write_text("".join(
        f"{digest(p)}  {p.name}\n" for p in sorted(output.iterdir())))
    print(f"{tag} ({track}): {len(manifest['assets'])} downloads plus manifest and checksums")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    parser.add_argument("--repo", default="apajon/rust-for-python-developers")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--check-tag", action="store_true")
    args = parser.parse_args()
    if args.check_tag:
        print(channel(args.tag))
    else:
        build(args.tag, args.repo, (args.out or ROOT / "dist" / args.tag).resolve())
