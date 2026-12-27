"""Optional browser regression tests. Run after publish.py."""

import os
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from playwright.sync_api import sync_playwright, expect


class Site(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


os.chdir(Path(__file__).resolve().parents[1])
with ThreadingHTTPServer(("127.0.0.1", 0), Site) as server, sync_playwright() as pw:
    Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://127.0.0.1:{server.server_port}/_site/"
    browser = pw.chromium.launch(executable_path=os.getenv("TEST_CHROME"))
    ctx = browser.new_context(permissions=["clipboard-write", "clipboard-read"])
    page = ctx.new_page()
    page.set_default_timeout(4000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("response", lambda r: errors.append(r.url) if r.status >= 400 else None)
    page.goto(url)
    expect(page.locator("html")).to_have_attribute("lang", "en")
    expect(page.locator("#resume")).to_have_attribute("href", "en/lessons/0.1.html")
    page.click("a[hreflang=fr]")
    expect(page).to_have_url(url + "fr/index.html")
    page.close()
    page = ctx.new_page()
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("response", lambda r: errors.append(r.url) if r.status >= 400 else None)
    page.goto(url + "#books")
    expect(page).to_have_url(url + "fr/index.html#books")
    page.goto(url + "en/lessons/1.7.html")
    expect(page).to_have_url(url + "en/lessons/1.7.html")
    page.goto(url)
    expect(page).to_have_url(url + "fr/index.html")
    page.keyboard.press("/")
    page.fill("input", "2.1")
    page.keyboard.press("Enter")
    expect(page).to_have_url(url + "fr/lessons/2.1.html")
    page.locator(".copy").first.click()
    expect(page.locator(".copy").first).to_have_text("Copié ✓")
    assert (
        page.evaluate("navigator.clipboard.readText()")
        == page.locator("code").first.text_content()
    )
    page.click(".theme")
    theme = page.locator("html").get_attribute("data-theme")
    page.click("#complete")
    page.click(".actions a")
    expect(page).to_have_url(url + "fr/solutions/2.1.html")
    page.click("a[hreflang=en]")
    expect(page).to_have_url(url + "en/solutions/2.1.html")
    page.click(".actions a")
    expect(page.locator("#complete")).to_have_attribute("aria-pressed", "true")
    page.goto(url)
    expect(page.locator("html")).to_have_attribute("lang", "en")
    expect(page.locator("html")).to_have_attribute("data-theme", theme)
    expect(page.locator("#count")).to_contain_text("1 / 54")
    page.click("#resume")
    expect(page).to_have_url(url + "en/lessons/2.2.html")
    for w in [320, 390, 768, 1024, 1440]:
        page.set_viewport_size(dict(width=w, height=810))
        for sub in [
            "",
            "en/index.html",
            "fr/lessons/3.6.html",
            "fr/solutions/2.1.html",
        ]:
            page.goto(url + sub)
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"), (
                w,
                sub,
            )
        if w < 850:
            page.click(".menu")
            expect(page.locator("#sidebar")).to_be_visible()
            page.keyboard.press("Escape")
            expect(page.locator("#sidebar")).not_to_be_visible()
    page.click(".find")
    page.fill("input", "emprunter")
    assert page.locator(".hit").count() > 0
    page.fill("input", "zzxxqqddgg")
    expect(page.locator("#results")).to_contain_text("Aucune")
    page.goto(url + "en/index.html")
    page.click(".find")
    page.fill("input", "8.7")
    page.keyboard.press("Enter")
    expect(page).to_have_url(url + "en/lessons/8.7.html")
    page.click(".actions a")
    expect(page).to_have_url(url + "en/solutions/8.7.html")
    page.click("a[hreflang=fr]")
    expect(page).to_have_url(url + "fr/solutions/8.7.html")
    assert not errors, errors
    browser.close()
    server.shutdown()
    print("Reader checks passed")
