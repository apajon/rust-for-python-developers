"""Structural audit. Word counts exclude fenced blocks and numbered examples."""
import re
import sys
import tomllib
from pathlib import Path
from statistics import median

from snippets import ROOT, MARK, FILES, NO_KIT


HEADINGS = {
    "fr": [
        ["Travail pratique", "Questions de contrôle", "Étude de cas",
         "Mise en pratique complémentaire"],
        ["Proposition", "Analyse et réponses", "Étude de cas",
         "Mise en pratique complémentaire"],
    ],
    "en": [
        ["Practice", "Check your understanding", "Case study", "Further practice"],
        ["Reference implementation", "Analysis and answers", "Case study",
         "Further practice"],
    ],
}


def analyze(text, expected, path):
    if text.count("~~~") % 2:
        raise ValueError(f"{path}: unclosed fence")
    sections = re.split(r"^## (.+)$", text, flags=re.M)
    names = sections[1::2]
    lang = path.parents[2].name
    module = int(path.parent.name[1:])
    number = path.stem
    solution = "solutions" in path.parts
    if module == 0:
        valid = len(names) >= 3 and len(set(names)) == len(names)
    elif solution:
        required = expected.copy()
        if number == "7.4":
            required[0] = {"fr": "Le client de supervision", "en": "The monitoring client"}[lang]
        valid = ([h for h in names if h in required] == required
                 and names[-2:] == required[-2:])
    elif module < 6:
        valid = names[-4:] == expected and all(names.count(h) == 1 for h in expected)
    else:
        # In the connected projects the lab itself is the practical assignment.
        # A transition to the next lesson can follow the three review sections.
        if module in (6, 7):
            lab = {"fr": "Atelier Cargo", "en": "Cargo lab"}[lang] + " · " + number
        elif module == 8:
            lab = {"fr": "Atelier Rust et Python", "en": "Rust and Python lab"}[lang] + " · " + number
        else:
            prefix = "1 • " if number == "9.1" else "4 • "
            lab = next((h for h in names if h.startswith(prefix)), "")
        required = [lab, *expected[1:]]
        bridge = module == 6 or number == "7.4"
        review = names[:-1] if bridge else names
        valid = ([h for h in names if h in required] == required
                 and review[-3:] == expected[1:])
    markers = re.findall(r"{{(download|starter|validation|pytest|answer) ([^}]+)}}", text)
    required_tags = []
    if number not in NO_KIT:
        if solution:
            required_tags = ["answer"] if module < 9 else []
        else:
            required_tags = ["download"]
            if 1 <= module <= 8:
                required_tags.append("starter")
            if module == 8:
                required_tags.append("pytest")
            elif any(tag == "validation" for tag, _ in markers) and 1 <= module <= 7:
                required_tags.append("validation")
    if markers != [(tag, number) for tag in required_tags]:
        raise ValueError(f"{path}: unexpected lab references {markers}")
    if not valid:
        raise ValueError(f"{path}: check sections {names}")
    if any(not body.strip() for body in sections[2::2]):
        raise ValueError(f"{path}: empty section")
    prose = re.sub(r"~~~.*?~~~", "", MARK.sub("", text), flags=re.S)
    prose = re.sub(r"^#+ .*$", "", prose, flags=re.M)
    return len(prose.split()), MARK.findall(text)


def run():
    ids = tomllib.loads((ROOT / "curriculum/lessons.toml").read_text())["lessons"]
    rows = []
    used = set()
    for n in ids:
        counts = []
        references = []
        for i, kind in enumerate(("lessons", "solutions")):
            pair = []
            for lang, headings in HEADINGS.items():
                p = ROOT / "content" / lang / kind / ("M" + n.split(".")[0]) / (n + ".md")
                text = p.read_text(encoding="utf-8")
                count, refs = analyze(text, headings[i], p)
                pair.append((refs, re.findall(r"{{(?!example )[^}]+}}", text),
                             set(re.findall(r"\bE[0-9]{4}\b", text))))
                counts.append(count)
            if pair[0] != pair[1]:
                raise ValueError(f"{kind}/{n}: inconsistent examples, lab references or diagnostics")
            references.extend(pair[0][0])
        used.update(references)
        rows.append([n, *counts, len(references)])
    if used != set(FILES):
        raise ValueError(f"Unmatched examples: {used ^ set(FILES)}")
    if "--table" in sys.argv:
        print("| ID | Cours FR | Cours EN | Corrigé FR | Corrigé EN | Exemples |")
        print("|---|---:|---:|---:|---:|---:|")
        for row in rows:
            print("| " + " | ".join(map(str, row)) + " |")
    else:
        print(len(rows), "pairs per language,", len(used), "shared examples")
        for col in list(zip(*rows))[1:5]:
            print("min / median / max", min(col), median(col), max(col))


if __name__ == "__main__":
    run()
