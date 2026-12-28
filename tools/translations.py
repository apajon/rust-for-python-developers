"""Compare the bilingual sources with explicit editorial checkpoints."""
import argparse
import hashlib
import json
import sys
import tomllib
from pathlib import Path

from snippets import MARK, FILES, ROOT, lab_files


def digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def check_drafts(root, ids):
    """Validate only submitted pages, without requiring a complete new edition."""
    drafts = root / "translations/drafts"
    for path in drafts.rglob("*.md"):
        parts = path.relative_to(drafts).parts
        if len(parts) != 4 or parts[1] not in ("lessons", "solutions"):
            raise ValueError(f"Invalid translation draft path: {path}")
        _, kind, module, filename = parts
        if path.stem not in ids or module != "M" + path.stem.split(".")[0]:
            raise ValueError(f"Unknown lesson in {path}")
        text = path.read_text(encoding="utf-8")
        if not text.strip() or (kind == "lessons" and not text.startswith("# ")):
            raise ValueError(f"Empty draft or missing lesson title in {path}")
        source = root / "content/fr" / kind / module / filename
        if "{{example" in MARK.sub("", text) or MARK.findall(text) != MARK.findall(source.read_text(encoding="utf-8")):
            raise ValueError(f"Check shared example IDs and order in {path}")


def snapshot(root, files):
    config = tomllib.loads((root / "curriculum/lessons.toml").read_text())
    src = config["source"]
    if src != "fr" or set(config["languages"]) != {"fr", "en"}:
        raise ValueError("Update the translation checker for the new language set")
    ids = config["lessons"]
    check_drafts(root, ids)
    result = {}
    modules = max(int(n.split(".")[0]) for n in ids) + 1
    for lang in (src, "en"):
        base = root / "content" / lang
        labels = (base / "modules.txt").read_text(encoding="utf-8").splitlines()
        if len(labels) != modules or not all(label.strip() for label in labels):
            raise ValueError(f"Invalid module list in {base}")
        for i, label in enumerate(labels):
            result.setdefault(f"M{i}", {})[lang] = digest(label)
    result["books"] = {
        f"{lang}/{name}": digest((root / "content" / lang / name).read_text(encoding="utf-8"))
        for lang in (src, "en")
        for name in ("references.md", "reperes.md")
    }
    for file in ("content/en/orbitlab.md", "projects/orbitlab/README.md"):
        result["books"][file] = digest((root / file).read_text(encoding="utf-8"))
    for n in ids:
        row = result[n] = {}
        lab = root / "exercises" / n
        if lab.is_dir():
            sources = [lab / "src/lib.rs", lab / "tests/validation.rs",
                       root / "answers" / (n + ".rs")]
            if n.startswith(("3.", "4.", "5.")):
                sources.append(lab / "diagnostics/experiment.rs")
            if (root / "answers" / n).is_dir():
                sources = lab_files(lab) + sorted((root / "answers" / n).rglob("*.rs"))
            for f in sources:
                row[str(f.relative_to(root))] = digest(f.read_text(encoding="utf-8"))
        for kind in ("lessons", "solutions"):
            rel = Path(kind) / ("M" + n.split(".")[0]) / (n + ".md")
            refs = None
            for lang in (src, "en"):
                path = root / "content" / lang / rel
                text = path.read_text(encoding="utf-8")
                if not text.strip() or "{{example" in MARK.sub("", text):
                    raise ValueError(f"Empty file or invalid reference in {path}")
                if kind == "lessons" and not text.startswith("# "):
                    raise ValueError(f"Missing title in {path}")
                row[f"{kind}/{lang}"] = digest(text)
                keys = MARK.findall(text)
                if refs is not None and keys != refs:
                    raise ValueError(f"Example order differs in {path}")
                refs = keys
            shared = {}
            for key in refs:
                if key not in files:
                    raise ValueError(f"Unknown example {key} in {rel}")
                file = files[key]
                shared[file.name] = digest(file.read_text(encoding="utf-8"))
            row[f"{kind}/examples"] = shared
    return result


def changes(old, new):
    for key in sorted(old.keys() | new.keys()):
        if key not in old:
            yield key, "new"
        elif key not in new:
            yield key, "removed"
        else:
            before, after = old[key], new[key]
            for part in sorted(before.keys() | after.keys()):
                if before.get(part) == after.get(part):
                    continue
                if part.endswith("/examples"):
                    a, b = before.get(part, {}), after.get(part, {})
                    for name in sorted(a.keys() | b.keys()):
                        if a.get(name) != b.get(name):
                            yield key, f"{part}/{name}"
                else:
                    yield key, part


def run(root, files, approve=()):
    path = root / "translations/en.json"
    new = snapshot(root, files)
    old = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(old, dict) or not all(isinstance(v, dict) for v in old.values()):
        raise ValueError("Invalid checkpoint")
    unknown = set(approve) - old.keys() - new.keys()
    if unknown:
        raise ValueError(f"Unknown IDs: {sorted(unknown)}")
    if approve:
        for key in approve:
            if key in new:
                old[key] = new[key]
            else:
                del old[key]
        tmp = path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(old, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        tmp.replace(path)
    pending = list(changes(old, new))
    for key, part in pending:
        print(f"Review {key}: {part}")
    print(f"{len(new)} tracked, {len(set(k for k, _ in pending))} pending")
    return int(bool(pending))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--approve", nargs="+", metavar="ID",
                        help="Record a reviewed lesson and solution or module title")
    args = parser.parse_args()
    try:
        sys.exit(run(ROOT, FILES, args.approve or ()))
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        sys.exit(f"Translation check failed: {error}")
