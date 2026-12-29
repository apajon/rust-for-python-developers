"""Structural audit. Word counts exclude fenced blocks and numbered examples."""
import re
import sys
import tomllib
from pathlib import Path
from statistics import median

from snippets import ROOT, MARK, FILES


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
    # Solutions may expand the analysis with titled diagnostic walkthroughs.
    if "solutions" in path.parts:
        valid = (names[:2] == expected[:2] and names[-2:] == expected[-2:]
                 and [h for h in names if h in expected] == expected)
    else:
        valid = names[-4:] == expected and all(names.count(h) == 1 for h in expected)
    if path.parent.name == "M0":
        # Narrative lessons have their own sequence of experiments and debriefs.
        valid = len(names) >= 3 and len(set(names)) == len(names)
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
                count, refs = analyze(p.read_text(), headings[i], p)
                pair.append(refs)
                counts.append(count)
            if pair[0] != pair[1]:
                raise ValueError(f"{kind}/{n}: inconsistent examples")
            references.extend(pair[0])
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
