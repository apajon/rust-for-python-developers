"""Optional local preflight, run after publication with PyMuPDF installed."""
from pathlib import Path
import tomllib
import pymupdf
from snippets import lab_url, NO_KIT

ids = tomllib.loads(Path("curriculum/lessons.toml").read_text())["lessons"]
for name in ("Cours", "Course", "Corriges", "Solutions"):
    with pymupdf.open(f"editions/Rust-V2-{name}.pdf") as doc:
        links = []
        toc = doc.get_toc()
        assert [row[1].split()[0] for row in toc[2:2+len(ids)]] == ids
        assert [(int(x["page"]) if isinstance(x["page"], str) else x["page"]+1) for p in (doc[2], doc[3]) for x in p.get_links()] == [
            r[2] for r in toc[2:]]
        for page in doc:
            assert (page.rect.width, page.rect.height) == (612, 792)
            links.extend(link["uri"] for link in page.get_links() if "uri" in link)
            num = page.number + 1
            if num == 1:
                continue
            x = 82 if num % 2 else 52
            spans = [s for block in page.get_text("dict")["blocks"]
                     for line in block.get("lines", []) for s in line["spans"]
                     if s["text"].strip()]
            for s in spans:
                left, top, right, bottom = s["bbox"]
                assert x-1 <= left and right <= x+479 and top >= 20 and bottom <= 764, (name,num,s)
                assert s["size"] >= 7.99, (name,num,s)
            body = [s for s in spans if 94 < s["origin"][1] < 740]
            assert len(body) >= 4, (name, num)
            if num > 4:
                assert "Bold" not in body[-1]["font"], (name,num)
        assert links == ([lab_url(n) for n in ids if n not in NO_KIT] if name in ("Cours", "Course") else [])
        print(name, len(doc), "pages verified")
