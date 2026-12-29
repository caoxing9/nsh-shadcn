const TOKENS = new RegExp([
  "(\\/\\/[^\\n]*)",
  "(\"(?:[^\"\\\\]|\\\\.)*\")",
  "(#\\[[^\\]]*\\])",
  "\\b(fn|let|move|use|pub|impl|for|in|if|else|match|mut|return|struct|enum|const|as|self|Self|import|from|export|default|function|async|await|true|false)\\b",
  "\\b([A-Z][A-Za-z0-9_]*)\\b",
  "\\b(\\d+(?:\\.\\d+)?)\\b",
  "\\b([a-z_][a-z0-9_]*)(?=\\s*\\(|!)",
].join("|"), "g");
const CLASSES = [null, "cm", "st", "at", "kw", "ty", "nu", "fn"];
function highlight(src) {
  let out = "", last = 0;
  src.replace(TOKENS, (m, ...groups) => {
    const at = groups[groups.length - 2];
    const k = groups.slice(0, 7).findIndex((g) => g !== undefined) + 1;
    out += esc(src.slice(last, at)) + `<span class="${CLASSES[k]}">${esc(m)}</span>`;
    last = at + m.length;
    return m;
  });
  return out + esc(src.slice(last));
}

function codeblock(src, { label = "", lang = "rust" } = {}) {
  const id = "c" + Math.random().toString(36).slice(2, 8);
  CODE[id] = src;
  return `<div class="codeblock">${label ? `<div class="label">${esc(label)}</div>` : ""}
    <pre><code>${lang === "sh" ? esc(src) : highlight(src)}</code></pre>
    <button class="icon-btn copy" data-copy="${id}" aria-label="${tr("Copy")}">${ICON.copy}</button></div>`;
}
const CODE = {};
document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-copy]");
  if (!btn) return;
  navigator.clipboard.writeText(CODE[btn.dataset.copy]).then(() => {
    btn.innerHTML = ICON.check;
    setTimeout(() => (btn.innerHTML = ICON.copy), 1400);
  });
});
