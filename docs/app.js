import init, { catalog, generate } from "./pkg/multilingual_alert_page.js";

const $ = (id) => document.getElementById(id);
let last = null;

function selectedLangs() {
  return [...document.querySelectorAll("#langs input:checked")].map((c) => c.value).join(",");
}

function update() {
  const r = JSON.parse(generate($("tpl").value, $("agency").value, $("location").value,
    $("time").value, $("url").value, selectedLangs(), new Date().toLocaleString()));
  if (r.error) { $("warnings").textContent = r.error; return; }
  last = r;
  $("wea").value = r.wea;
  $("count").textContent = `${r.wea_chars} of 360 characters` + (r.wea_chars > 90 ? " (longer than the 90-character limit of older phones)" : "");
  $("count").className = r.wea_chars > 360 ? "over" : "";
  const w = $("warnings"); w.replaceChildren();
  for (const msg of r.warnings) { const li = document.createElement("li"); li.textContent = msg; w.append(li); }
  const p = $("preview"); p.replaceChildren();
  for (const t of r.texts) {
    const s = document.createElement("section");
    s.lang = t.code; s.dir = t.rtl ? "rtl" : "ltr";
    const h = document.createElement("h3"); h.textContent = `${t.native} (${t.english})`;
    const para = document.createElement("p"); para.textContent = t.text;
    const b = document.createElement("button"); b.type = "button"; b.textContent = "Copy"; b.lang = "en"; b.setAttribute("aria-label", `Copy ${t.english} text`);
    b.addEventListener("click", () => copy(t.text, b));
    s.append(h, para, b); p.append(s);
  }
}

async function copy(text, btn) {
  try { await navigator.clipboard.writeText(text); const o = btn.textContent; btn.textContent = "Copied"; setTimeout(() => btn.textContent = o, 1200); }
  catch { alert("Copy failed. Select the text and copy it by hand."); }
}

function download() {
  if (!last) return;
  const blob = new Blob([last.html], { type: "text/html;charset=utf-8" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = `alert-${last.id}.html`;
  document.body.append(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

await init();
const cat = JSON.parse(catalog());
for (const t of cat.templates) {
  const o = document.createElement("option"); o.value = t.id; o.textContent = t.name; $("tpl").append(o);
}
for (const l of cat.langs) {
  if (l.code === "en") continue;
  const lab = document.createElement("label");
  const c = document.createElement("input"); c.type = "checkbox"; c.value = l.code; c.checked = true;
  const span = document.createElement("span"); span.textContent = ` ${l.english} `;
  const n = document.createElement("span"); n.textContent = l.native; n.lang = l.code; n.dir = l.rtl ? "rtl" : "ltr";
  lab.append(c, span, n); $("langs").append(lab);
}
$("form").addEventListener("input", update);
$("form").addEventListener("change", update);
$("all").addEventListener("click", () => { document.querySelectorAll("#langs input").forEach((c) => c.checked = true); update(); });
$("none").addEventListener("click", () => { document.querySelectorAll("#langs input").forEach((c) => c.checked = false); update(); });
$("copywea").addEventListener("click", (e) => copy($("wea").value, e.target));
$("copyall").addEventListener("click", (e) => last && copy(last.plain, e.target));
$("download").addEventListener("click", download);
update();
