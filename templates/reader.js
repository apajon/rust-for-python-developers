"use strict";
const $ = s => document.querySelector(s);
const all = s => [...document.querySelectorAll(s)];
const lang = document.documentElement.lang;
const tr = (fr,en) => lang === "fr" ? fr : en;
const {id,prefix,kind} = document.body.dataset;
const index = window.courseIndex;
const path = n => prefix+"lessons/"+n+".html";
const namespace = "rust-for-python-developers:v1:";
const notice = $(".notice");
function storage(key,value) {
  try {
    if (value !== undefined) localStorage.setItem(namespace+key,value);
    return localStorage.getItem(namespace+key);
  } catch {
    notice.textContent=tr("Stockage local indisponible.","Local storage unavailable.");
    return null;
  }
}
const languageLink = $("a[hreflang]");
languageLink.addEventListener("click", () => {
  storage("language", languageLink.hreflang);
});
function theme(value) {
  document.documentElement.dataset.theme=value;
  $(".theme").textContent=value==="dark"?"☀":"☾";
  $(".theme").setAttribute("aria-pressed",value==="dark");
}
theme(storage("theme") || (matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light"));
$(".theme").onclick=()=> {
  const next=document.documentElement.dataset.theme==="dark"?"light":"dark";
  storage("theme",next);
  theme(next);
};
const menu=$(".menu");
function toggle(open) {
  $("#sidebar").classList.toggle("open",open);
  if(open && active) $("#sidebar").scrollTop=Math.max(0,active.offsetTop-175);
  menu.setAttribute("aria-expanded",open);
  menu.textContent=open?"×":"☰";
}
if(menu) menu.onclick=()=>toggle(!$("#sidebar").classList.contains("open"));
const active=$(".entry[aria-current]");
if(active) $("#sidebar").scrollTop=Math.max(0,active.offsetTop-175);
const done = new Set(index.filter(x=>storage("done:"+x.id)==="1").map(x=>x.id));
if(id && kind==="lessons") storage("last:"+lang,id);
function refresh(){
  $("#count").textContent=tr("Progression","Progress")+" · "+done.size+" / "+index.length;
  $(".track i").style.width=(100*done.size/index.length)+"%";
  all(".entry").forEach(a=>a.classList.toggle("done",done.has(a.dataset.id)));
  const button=$("#complete");
  if(button){
    button.textContent=done.has(id)?tr("✓ Terminée · annuler","✓ Completed · undo"):tr("Marquer comme terminée","Mark complete");
    button.setAttribute("aria-pressed",done.has(id));
  }
}
refresh();
if($("#complete")) $("#complete").onclick=()=>{
  if(done.has(id)) done.delete(id); else done.add(id);
  storage("done:"+id,done.has(id)?"1":"0");
  refresh();
};
if($("#resume")){
  const last=storage("last:"+lang);
  const at=index.findIndex(x=>x.id===last);
  if(at>=0) {
    const next=done.has(last)?index.slice(at+1).concat(index.slice(0,at)).find(x=>!done.has(x.id)):index[at];
    $("#resume").textContent=(next?tr("Reprendre","Resume"):tr("Relire","Review"))+" · "+(next?.id||last)+" →";
    $("#resume").href=path(next?.id||last);
  }
}
if(location.protocol==="file:") notice.textContent=tr("Pour partager ta progression entre les pages, ouvre le site via un serveur local.","Serve this folder locally to share progress across pages.");
const dialog=$("dialog"), input=$("input"), results=$("#results");
const normalize=s=>s.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g,"");
function search(){
  results.replaceChildren();
  const q=normalize(input.value.trim());
  const hits=[];
  for(const item of index){
    const title=normalize(item.title);
    const text=normalize(item.text);
    const hay=normalize(item.id+" "+item.module)+" "+title+" "+text;
    if(!q.split(/\s+/).every(word=>hay.includes(word))) continue;
    const rank=q===item.id?3:title.includes(q)?2:text.includes(q)?1:0;
    hits.push({item,rank,offset:Math.max(0,text.indexOf(q)-30)});
  }
  hits.sort((a,b)=>b.rank-a.rank);
  for(const {item,offset} of hits){
    const link=document.createElement("a");
    link.className="hit";link.href=path(item.id);
    link.textContent=item.id+" · "+item.title;
    const summary=document.createElement("span");
    summary.textContent=q?(offset?"…":"")+item.text.slice(offset,offset+100)+"…":item.module;
    link.append(summary);results.append(link);
  }
  if(!hits.length) results.textContent=tr("Aucune leçon trouvée.","No matching lessons.");
  results.scrollTop=0;
}
$(".find").onclick=()=>{dialog.showModal();input.focus();input.select();search()};
$(".close").onclick=()=>dialog.close();
input.oninput=search;
input.onkeydown=e=>{if(e.key==="Enter") results.querySelector("a")?.click()};
document.addEventListener("keydown",e=>{
  if(dialog.open) return;
  if(e.key==="Escape" && menu) toggle(false);
  if(e.key==="/" && !e.ctrlKey && !e.metaKey){e.preventDefault();$(".find").click()}
});
all(".copy").forEach(button=>button.onclick=async()=>{
  const code=button.closest("figure").querySelector("code");
  try{
    await navigator.clipboard.writeText(code.textContent);
    button.textContent=tr("Copié ✓","Copied ✓");
  }catch{
    const range=document.createRange(); range.selectNodeContents(code);
    const sel=getSelection();sel.removeAllRanges();sel.addRange(range);
    button.textContent=document.execCommand("copy")?tr("Copié ✓","Copied ✓"):tr("Sélectionné","Selected");
  }
  setTimeout(()=>button.textContent=tr("Copier","Copy"),1800);
});
const headings=all("article h3");
function sync(){
  const current=headings.filter(h=>h.getBoundingClientRect().top<=112).pop();
  all(".toc a").forEach(a=>a.classList.toggle("active",a.hash==="#"+current?.id));
}
if(headings.length){sync();addEventListener("scroll",sync,{passive:true})}
