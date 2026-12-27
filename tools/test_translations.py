"""Simulate editorial changes away from the working tree."""
import io
import shutil
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

from translations import FILES, ROOT, run


class Review(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for folder in ("content", "curriculum", "translations"):
            shutil.copytree(ROOT / folder, self.root / folder)
        guide = Path("projects/smartvalue/README.md")
        (self.root / guide).parent.mkdir(parents=True)
        shutil.copy(ROOT / guide, self.root / guide)
        self.files = dict(FILES)
        self.lock = self.root / "translations/en.json"
        self.lock.write_text("{}")
        import tomllib
        ids = tomllib.loads((self.root / "curriculum/lessons.toml").read_text())["lessons"]
        labels = (self.root / "content/fr/modules.txt").read_text().splitlines()
        self.check(0, ids + ["books"] + [f"M{i}" for i in range(len(labels))])

    def check(self, status, ids=()):
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(run(self.root, self.files, ids), status)
        return out.getvalue()

    def test_draft_without_solution(self):
        before = self.lock.read_bytes()
        p = self.root / "translations/drafts/pt-BR/lessons/M2/2.1.md"
        p.parent.mkdir(parents=True, exist_ok=True)
        text = (self.root / "content/en/lessons/M2/2.1.md").read_text()
        p.write_text(text)
        self.check(0)
        self.assertEqual(before, self.lock.read_bytes())
        p.write_text(text.replace("{{example l2.1-1}}", ""))
        with self.assertRaises(ValueError):
            self.check(0)

    def test_selective_review(self):
        before = self.lock.read_bytes()
        for rel in ("fr/lessons/M2/2.1.md", "en/solutions/M3/3.6.md"):
            with (self.root / "content" / rel).open("a") as f:
                f.write("\nChange\n")
        self.assertIn("2.1: lessons/fr", self.check(1))
        self.assertEqual(before, self.lock.read_bytes())
        self.assertIn("3.6: solutions/en", self.check(1, ["2.1"]))
        self.assertNotIn("Review 2.1:", self.check(1))
        self.check(0, ["3.6"])

    def test_shared_code(self):
        path = self.root / FILES["l2.1-1"].name
        path.write_text("fn main() {}\n// Changed example")
        self.files["l2.1-1"] = path
        self.assertIn("2.1: lessons/examples/l2.1-1.rs", self.check(1))

    def test_invalid_reference(self):
        p = self.root / "content/en/lessons/M2/2.1.md"
        p.write_text(p.read_text().replace("{{example l2.1-1}}", ""))
        with self.assertRaises(ValueError):
            self.check(0, ["2.1"])

    def test_module(self):
        p = self.root / "content/fr/modules.txt"
        p.write_text("New " + p.read_text())
        self.assertIn("M0: fr", self.check(1))
        self.check(0, ["M0"])

    def test_missing_page(self):
        (self.root / "content/en/solutions/M2/2.1.md").unlink()
        with self.assertRaises(FileNotFoundError):
            self.check(0, ["2.1"])

    def test_unknown_id(self):
        before = self.lock.read_bytes()
        with self.assertRaises(ValueError):
            self.check(0, ["2.1", "unknown"])
        self.assertEqual(before, self.lock.read_bytes())


if __name__ == "__main__":
    unittest.main()
