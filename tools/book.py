"""Édition locale. Python 3.12 et reportlab 4.4.10."""
if __package__:
    from .snippets import expand, LAB_BASE
else:
    from snippets import expand, LAB_BASE
from pathlib import Path
import os,re,html
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics as pm
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.utils import simpleSplit
from reportlab.lib.colors import HexColor
os.chdir(Path(__file__).resolve().parents[1])
for k,f in zip('sbmt',['Sans','Sans-Bold','SansMono','Serif']):
    pm.registerFont(TTFont(k,'assets/fonts/DejaVu'+f+'.ttf'))
BOOKS = {"fr": ("Cours", "Corriges", "livres.zip"),
         "en": ("Course", "Solutions", "books.zip")}
dest=Path('editions')
dest.mkdir(exist_ok=True)
esc=html.escape
css="""
body{color:#172f40;background:#f9f8f3;font:19px/1.65 Georgia,serif;margin:auto;max-width:780px;padding:4vw}a{color:#00655e;text-decoration:none}a:hover{text-decoration:underline}header,section{padding:2em 0;border-top:2px solid #193849}h1,h2,h3,nav,small{font-family:system-ui,sans-serif;line-height:1.22}h1{font-size:clamp(2em,7vw,4em);letter-spacing:-.05em}h3,small{color:#a23f20}nav{font-size:16px}nav a{display:block;padding:.3em}pre{font:15px/1.5 Menlo,monospace;padding:1em;overflow:auto;background:#e5eeed;border-left:4px solid #00655e}section{margin-top:3em}small{font-weight:bold}footer{font:15px system-ui}section h2{font-size:1.7em}section h3{margin-top:1.8em}pre{tab-size:4}nav a:hover{background:#e5eeed} @media print{section{break-before:page}pre{white-space:pre-wrap}}
"""
def parse(src):
    src = expand(src)
    blocks=[]; lang=None
    for line in src.splitlines():
        if line.startswith('~~~'):
            if lang is None: lang=line[3:]; lines=[]
            else: blocks.append(('code','\n'.join(lines))); lang=None
        elif lang is not None: lines.append(line)
        elif line.startswith("|") and line.endswith("|"):
            cells = [cell.strip() for cell in line[1:-1].split("|")]
            if all(re.fullmatch(r"-+", cell) for cell in cells):
                continue
            if not blocks or blocks[-1][0] != "table":
                blocks.append(("table", []))
            table = blocks[-1][1]
            if table and len(cells) != len(table[0]):
                raise ValueError(line)
            table.append(cells)
        elif line.startswith('## '): blocks.append(('head',line[3:]))
        elif line and not line.startswith('# '): blocks.append(('body',line))
    assert lang is None
    return blocks



def table_html(rows):
    def row(items, tag):
        return "<tr>" + "".join(f"<{tag}>{esc(cell)}</{tag}>" for cell in items) + "</tr>"
    return ('<div class="course-table"><table><thead>' + row(rows[0], "th")
            + "</thead><tbody>" + "".join(row(cells, "td") for cells in rows[1:])
            + "</tbody></table></div>")


table_css = """.course-table{overflow:auto;margin:1.25em 0;max-width:100%}
.course-table table{border-collapse:collapse;width:100%;font:normal .92em/1.5 system-ui}
.course-table :is(td,th){padding:.52em .8em;text-align:left;vertical-align:top;border:1px solid #80969a70}
.course-table th{background:#00685f;color:#fff}
.course-table tr:nth-child(even){background:#78969815}"""
css += table_css


def render(corr, lang="fr", *, dest=dest, version="", exercise_url=""):
    def download(original):
        return exercise_url or original
    base = Path("content") / lang
    modules = (base / "modules.txt").read_text().splitlines()
    def tr(fr, en):
        return fr if lang == "fr" else en
    what = BOOKS[lang][int(corr)]
    label = (tr("II   /   Corrigés et annexes", "II   /   Solutions and appendices") if corr
             else tr("I   /   Cours et exercices", "I   /   Course and exercises"))
    if version:
        label += "   /   " + version
    contents = tr("Sommaire", "Contents")
    heading = tr("Rust pour développeurs Python", "Rust for Python Developers")
    accent='#9b4024' if corr else '#00685f'
    navy='#162f41'
    entries=[]
    for p in sorted((base / "lessons").glob('M*/*.md')):
        n=p.stem; title=p.read_text().splitlines()[0][2:]
        src=((base / "solutions")/p.parent.name/p.name if corr else p).read_text()
        entries.append((n,title,parse(src)))
    if corr:
        for root,letter,files in [('robot','A',['Cargo.toml','src/main.rs']),('orbitlab','B',['README.md','core/Cargo.toml','core/src/lib.rs','native/Cargo.toml','native/pyproject.toml','native/src/lib.rs','reference.py','tests/test_contract.py','demo.py','tests/test_prediction.py','bench.py','replay.py'])]:
            for i,f in enumerate(files,1):
                src=(Path("projects")/root/f).read_text()
                if lang == "en" and f == "README.md":
                    commands = next(v for k,v in parse(src) if k == "code")
                    src = (base / "orbitlab.md").read_text().replace(
                        "{{commands}}", "~~~sh\n" + commands + "\n~~~")
                blocks=parse(src) if f.endswith('.md') else [('code',src)]
                entries.append((letter+'.'+str(i),root+' / '+f,blocks))
    refs=(base / "references.md").read_text()
    notice = tr("Licences et attribution", "Licensing and attribution")
    credit = tr("Textes et illustrations", "Text and illustrations")
    mit = Path("LICENSES/MIT.txt").read_text().strip().split("\n\n")
    refs += (f"\n## {notice}\nRust for Python Developers © 2026 Adrien Pajon et al.\n"
             "https://apajon.github.io/rust-for-python-developers/\n"
             f"{credit} · CC BY-SA 4.0 · https://creativecommons.org/licenses/by-sa/4.0/\n"
             "## Code · MIT License\n" + "\n".join(" ".join(x.splitlines()) for x in mit[1:]))
    entries.append(('R',tr('Pour aller plus loin','Further reading'),parse(refs)))
    intro=parse((base / "reperes.md").read_text())
    def group(n):
        a=n[0]
        return 'M'+a+'   /   '+modules[int(a)] if a.isdigit() else {'A':tr('Annexe A   /   Robot planaire','Appendix A   /   Planar robot'),'B':tr('Annexe B   /   OrbitLab','Appendix B   /   OrbitLab'),'R':'Documentation'}[a]
    for turn in range(2):
        if not turn: pages={}
        c=canvas.Canvas(str(dest/('Rust-V2-'+what+'.pdf')),pagesize=(612,792),invariant=1)
        c.setTitle(heading+'   |   '+label)
        c.setAuthor(heading)
        def txt(x,y,v,font='s',size=11,color=navy,right=False):
            c.setFillColor(HexColor(color));c.setFont(font,size)
            (c.drawRightString if right else c.drawString)(x,792-y,v)
        def box(x,y,w,h,col):
            c.setFillColor(HexColor(col));c.rect(x,792-y-h,w,h,stroke=0,fill=1)
        def start(key,top):
            num=c.getPageNumber(); x=82 if num%2 else 52
            box(x,43,478,1,accent)
            txt(x,34,top,'b',9,accent)
            txt(x+478,34,'RUST   /   PYTHON','b',9,navy,True)
            txt(x,753,label,'s',9)
            txt(x+478,753,str(num).zfill(2),'b',10,accent,True)
            if key:
                c.bookmarkPage(key); c.addOutlineEntry(top if key=='toc' else tr('Mode de lecture','How to use this book') if key=='intro' else key+'   '+title,key)
            return x
        def sheet(key,title,blocks,top):
            x=start(key,top)
            t=title if key=='intro' else key+'   '+title
            size=min(22,470/pm.stringWidth(t,'b',1))
            txt(x,91,t,'b',size)
            def layout(scale):
                rows=[]
                for typ,v in blocks:
                    if typ=='body' and v.startswith(LAB_BASE + 'Rust-M'):
                        rows.append(('link',[v],'s',9.5,15,9))
                    elif typ == "table":
                        width = 478 / len(v[0])
                        lines = []
                        for i, cells in enumerate(v):
                            split = [simpleSplit(cell, 'b' if i == 0 else 's', 9.5, width-14) for cell in cells]
                            for j in range(max(map(len, split))):
                                lines.append((i, [col[j] if j < len(col) else '' for col in split]))
                        rows.append((typ, lines, 's', 9.5, 17, 12))
                    elif typ=='code':
                        lines=v.rstrip().splitlines()
                        size=min(10.2*scale,449/max(1,max(pm.stringWidth(l,'m',1) for l in lines)))
                        rows.append((typ,lines,'m',size,size*1.36,20))
                    else:
                        font,size,lead,gap=('b',12,17,9) if typ=='head' else ('t',11.6,17.6,12)
                        rows.append((typ,simpleSplit(v,font,size*scale,476),font,size*scale,lead*scale,gap*scale))
                return rows
            rows=layout(1)
            y=113
            for idx,(typ,ls,font,size,lead,gap) in enumerate(rows):
                if size<8: print('small',key,size)
                def cont():
                    c.showPage(); xx=start(None,top)
                    subtitle = t + tr('   /   suite','   /   continued')
                    txt(xx,78,subtitle,'b',min(13,470/pm.stringWidth(subtitle,'b',1)))
                    return xx,95
                if typ == "table":
                    height = len(ls) * lead
                    if height > 610:
                        raise ValueError("Table too long for one page")
                    if y + height > 729:
                        x,y = cont()
                    for i, cells in ls:
                        box(x,y,478,lead,accent if i == 0 else ('#edf2f3' if i%2 else '#f7f9f9'))
                        for j, cell in enumerate(cells):
                            txt(x+7+j*478/len(cells),y+12,cell,'b' if i == 0 else 's',size,'#ffffff' if i == 0 else navy)
                        y += lead
                    y += gap
                elif typ=='code':
                    while ls:
                        cap=int((724-y-20)/lead)
                        if cap<min(14,len(ls)): x,y=cont();continue
                        if cap<len(ls) and len(ls)-cap<4: cap=max(4,len(ls)-4)
                        piece,ls=ls[:cap],ls[cap:]
                        h=len(piece)*lead+14
                        box(x,y,478,h,'#edf2f3');box(x,y,2,h,accent)
                        y+=6
                        for line in piece:
                            txt(x+12,y+size,line,font,size);y+=lead
                        y+=17
                else:
                    reserve=0
                    if typ=='head' and idx+1<len(rows):
                        follow=rows[idx+1]
                        reserve=gap+min(14,len(follow[1]))*follow[4]+(26 if follow[0]=='code' else 0)
                        if ls[0].startswith(('Complément ', 'Optional practice ', 'Bilan du module', 'Wrapping up')) or ls[0] in ('Travail pratique','Étude de cas','Practice','Case study'):
                            reserve=min(490,gap+sum(len(r[1])*r[4]+r[5] for r in rows[idx+1:])-rows[-1][5])
                    if y+len(ls)*lead+reserve>729: x,y=cont()
                    for line in ls:
                        if typ=='link':
                            c.linkURL(download(line),(x,792-y-lead,x+476,792-y),relative=0)
                        if typ == "link" and version:
                            line = tr("Télécharger les exercices", "Download exercises") + " · " + version
                        txt(x,y+size,line,font,size,accent if typ in ('head','link') else navy)
                        y+=lead
                    y+=gap
            c.showPage()
        box(82,75,52,7,accent)
        txt(82,116,tr('LIVRE DE COURS     /     ','TEXTBOOK     /     ')+label,'b',11,accent)
        txt(80,213,'Rust','b',72)
        txt(82,266,tr('pour développeurs Python','for Python Developers'),'b',30)
        txt(82,306,tr('Des premiers types à une extension native','From basic types to a native extension'),'t',18)
        for i in range(8):
            x=128+49*i; y=504-12*i
            c.setStrokeColor(HexColor(accent));c.setLineWidth(2)
            c.line(x,792-y,x+42,792-y-37);c.line(x+42,792-y-37,x+63,792-y+21)
            for a,b in [(x,y),(x+42,y+37),(x+63,y-21)]:
                c.setFillColor(HexColor(navy));c.circle(a,792-b,4,fill=1,stroke=0)
        txt(82,659,tr('Robot planaire 2R   /   OrbitLab   /   PyO3','Planar 2R robot   /   OrbitLab   /   PyO3'),'b',14)
        txt(82,690,tr('2e édition    •    Rust 2024     •     CPython 3.12     •     Volume ','Second edition    •    Rust 2024     •     CPython 3.12     •     Volume ')+('II' if corr else 'I'),'s',11,accent)
        c.showPage()
        sheet('intro',tr('Mode de lecture','How to use this book'),intro,tr('Avant de commencer','Getting started'))
        for j,part in enumerate([entries[:28],entries[28:]]):
            x=start('toc' if not j else None,contents+'   /   '+str(j+1))
            y=67; last=''
            for n,t,_ in part:
                if n[0]!=last:
                    txt(x,y,group(n[0]),'b',10,accent);y+=16;last=n[0]
                txt(x,y,n,'b',9);txt(x+38,y,t,'s',10)
                txt(x+478,y,str(pages.get(n,'')),'b',9,accent,True)
                if turn:c.linkRect('',n,(x,792-y-3,x+478,792-y+10),relative=0,thickness=0)
                y+=12.5 if len(part)>32 else 18
            if y>747:print('TOC',y)
            c.showPage()
        for n,title,blocks in entries:
            pages[n]=c.getPageNumber()
            sheet(n,title,blocks,group(n))
        c.save()
    def htmlblocks(b):
        return ''.join(table_html(v) if k=='table' else f'<p><a href="{esc(download(v))}">{tr("Télécharger les exercices","Download exercises")} · {esc(download(v).split("/")[-1])}</a></p>' if k=='body' and v.startswith(LAB_BASE + 'Rust-M') else '<'+tag+'>'+esc(v)+'</'+tag+'>' for k,v in b for tag in [{'code':'pre','body':'p','head':'h3','table':'div'}[k]])
    h=['<!doctype html><html lang="'+lang+'"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Rust • '+label+'</title><style>'+css+'</style><header><small>'+label+'</small><h1>'+heading+'</h1></header>',htmlblocks(intro),'<nav id="toc"><h2>'+contents+'</h2>']
    last=''
    for i,(n,t,b) in enumerate(entries):
        if n[0]!=last:h.append('<h3>'+group(n)+'</h3>');last=n[0]
        h.append(f'<a href="#l{n}">{n}　{esc(t)}</a>')
    h.append('</nav>')
    for i,(n,t,b) in enumerate(entries):
        prevlink=f'<a href="#l{entries[i-1][0]}">← {entries[i-1][0]}</a> · ' if i else ''
        nextlink=f' · <a href="#l{entries[i+1][0]}">{entries[i+1][0]} →</a>' if i+1<len(entries) else ''
        h.append(f'<section id="l{n}"><small>{group(n)}</small><h2>{n}　{esc(t)}</h2>'+htmlblocks(b)+f'<footer>{prevlink}<a href="#toc">↑ {contents}</a>{nextlink}</footer></section>')
    (dest/('Rust-V2-'+what+'.html')).write_text(''.join(h)+'</html>',encoding='utf8')
if __name__ == "__main__":
    for lang in BOOKS:
        for corr in (False, True): render(corr, lang)
