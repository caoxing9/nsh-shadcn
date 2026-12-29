const DRAWN_BY = { browser: "shadcn/ui in a browser", native: "nsh-shadcn in a macOS window" };
function comparisonShot(c, drawnBy) {
  const shot = (scheme, className) =>
    `<img class="${className}" src="compare/${c.id}-${drawnBy}-${scheme}.webp" alt="${esc(c.title)}, ${DRAWN_BY[drawnBy]}, ${scheme}" width="1100" height="800" loading="lazy" decoding="async">`;
  return `<figure>${shot("light", "light")}${shot("dark", "dark-img")}<figcaption>${DRAWN_BY[drawnBy]}</figcaption></figure>`;
}
function comparison(c) {
  return `<section class="comparison"><h2 id="${c.id}"><a href="${link(c.id)}">${esc(c.title)}</a></h2>
    <div class="pair">${Object.keys(DRAWN_BY).map((by) => comparisonShot(c, by)).join("")}</div>
    ${c.notes.length ? `<details><summary>Where NSH differs</summary><ul class="notes">${c.notes.map((n) => `<li>${inline(n)}</li>`).join("")}</ul></details>` : ""}</section>`;
}
function comparePage() {
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="./">Docs</a>${ICON.right}<span>Compare</span></div>
    <h1>Compared with shadcn/ui</h1>
    <p class="lead">__COMPARE_LEAD__</p>
    <div class="prose compare-method">__COMPARE_METHOD__</div>
    ${DATA.map(comparison).join("")}
  </div></div>`;
}
