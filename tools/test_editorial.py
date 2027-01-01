"""Keep the narrative labs checkable without imposing one template on the book."""
import unittest
from editorial import HEADINGS, ROOT, analyze


class Editorial(unittest.TestCase):
    def check_edit(self, lang, kind, number, before, after):
        path = ROOT / "content" / lang / kind / ("M" + number[0]) / (number + ".md")
        original = path.read_text(encoding="utf-8")
        headings = HEADINGS[lang][int(kind == "solutions")]
        analyze(original, headings, path)
        self.assertIn(before, original)
        with self.assertRaises(ValueError):
            analyze(original.replace(before, after, 1), headings, path)

    def test_missing_review_before_transition(self):
        self.check_edit("fr", "lessons", "6.1", "## Questions de contrôle", "")

    def test_crossed_starter(self):
        self.check_edit("en", "lessons", "7.4", "{{starter 7.4}}", "{{starter 7.3}}")

    def test_missing_python_contract(self):
        self.check_edit("fr", "lessons", "8.5", "{{pytest 8.5}}", "")

    def test_wrong_solution(self):
        self.check_edit("en", "solutions", "8.3", "{{answer 8.3}}", "{{answer 8.4}}")

    def test_missing_capstone_entry(self):
        self.check_edit("fr", "lessons", "9.2", "## 4 •", "## 5 •")

    def test_unclosed_block(self):
        self.check_edit("en", "lessons", "9.2", "~~~text", "")


if __name__ == "__main__":
    unittest.main()
