const DRAWN_BY = { browser: tr("shadcn/ui in a browser"), native: tr("nsh-shadcn in a macOS window") };
function comparisonShot(c, drawnBy) {
  const shot = (scheme, className) =>
    `<img class="${className}" src="${SHARED}compare/${c.id}-${drawnBy}-${scheme}.webp" alt="${esc(c.title)}, ${DRAWN_BY[drawnBy]}, ${tr(scheme)}" width="1100" height="800" loading="lazy" decoding="async">`;
  return `<figure>${shot("light", "light")}${shot("dark", "dark-img")}<figcaption>${DRAWN_BY[drawnBy]}</figcaption></figure>`;
}
function comparison(c) {
  return `<section class="comparison"><h2 id="${c.id}"><a href="${link(c.id)}">${esc(c.title)}</a></h2>
    <div class="pair">${Object.keys(DRAWN_BY).map((by) => comparisonShot(c, by)).join("")}</div>
    ${c.notes.length ? `<details><summary>${tr("Where NSH differs")}</summary><ul class="notes" lang="en">${c.notes.map((n) => `<li>${inline(n)}</li>`).join("")}</ul></details>` : ""}</section>`;
}
function comparePage() {
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="./">${tr("Docs")}</a>${ICON.right}<span>${tr("Compare")}</span></div>
    <h1>${tr("Compared with shadcn/ui")}</h1>
    <p class="lead">${tr("Every component twice: shadcn/ui's own classes in a browser, and nsh-shadcn in a native window.")}</p>
    <div class="prose compare-method"><p>${tr(`The first picture is a web page with shadcn/ui's markup and Tailwind classes, copied from its new-york-v4 source and
      drawn by a browser; it is not shadcn/ui's React code running. The second is the same page in Rust, drawn by NSH with native
      views in a macOS window. Both are 880 × 640 points. The theme button at the top shows them in light or dark.`)}</p>
      <p>${tr(`They are close, not identical: the platform draws the text, and focus rings and some sizes can differ. A component's
      known differences are listed under its pictures. The <a href="{pages}">web pages</a> and the <a href="{gallery}">gallery</a> are
      in the repository, so you can make the pictures yourself.`, { pages: `${REPO}/tree/main/tools/reference`, gallery: `${REPO}/tree/main/examples/gallery` })}</p></div>
    ${DATA.map(comparison).join("")}
  </div></div>`;
}
