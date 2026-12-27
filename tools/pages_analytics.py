"""Insert Cloudflare Web Analytics only into the deployed interactive reader."""
import os
import re
from pathlib import Path

BEACON = "https://static.cloudflareinsights.com/beacon.min.js"


def inject(root, token):
    token = token.strip()
    if not token:
        return 0
    if not re.fullmatch(r"[a-fA-F0-9]{32}", token):
        raise ValueError("Expected a 32-digit hexadecimal Web Analytics site token")
    tag = (f'<script defer src="{BEACON}" '
           f"""data-cf-beacon='{{"token":"{token}"}}'></script>""")
    count = 0
    for path in root.rglob("*.html"):
        page = path.read_text(encoding="utf-8")
        if '<body data-id="' not in page:
            continue
        if BEACON in page:
            if page.count(tag) != 1 or page.count(BEACON) != 1:
                raise ValueError(f"Unexpected analytics tag in {path}")
            continue
        if page.count("</body>") != 1:
            raise ValueError(f"Invalid reader page {path}")
        path.write_text(page.replace("</body>", tag + "\n</body>"), encoding="utf-8")
        count += 1
    return count


if __name__ == "__main__":
    variable = os.getenv("CF_WEB_ANALYTICS_TOKEN", "").strip()
    if variable:
        print("Cloudflare Web Analytics pages:", inject(Path("_site"), variable))
    else:
        print("No CF_WEB_ANALYTICS_TOKEN configured. Deploying without analytics.")
